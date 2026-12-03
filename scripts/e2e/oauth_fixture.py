"""Private HTTPS issuer with seeded negatives and genuinely distinct RSA keys."""
import asyncio
import base64
import json
from pathlib import Path
import random
import ssl
import subprocess
import tempfile
import threading
import time
import urllib.request
import urllib.error
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

SEED=0x719

def b64(value):return base64.urlsafe_b64encode(value).rstrip(b'=').decode()

def run(*args,**kw):
    home=next((arg.parent for arg in args if isinstance(arg,Path)),Path('/tmp'))
    return subprocess.run(['openssl',*map(str,args)],check=True,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env={'HOME':str(home),'PATH':'/usr/bin:/bin'},**kw).stdout

def jwk(key,kid):
    modulus=run('rsa','-in',key,'-modulus','-noout').decode().strip().split('=',1)[1]
    return {'kty':'RSA','alg':'RS256','use':'sig','kid':kid,'n':b64(bytes.fromhex(modulus)),'e':'AQAB'}

async def oauth_case(m):
    rng=random.Random(SEED)
    with tempfile.TemporaryDirectory(prefix='squad-oauth-') as directory:
        home=Path(directory);ca_key=home/'ca.key';ca=home/'ca.pem'
        config=home/'ca.cfg';config.write_text('[req]\ndistinguished_name=dn\nx509_extensions=ext\nprompt=no\n[dn]\nCN=Fixture CA\n[ext]\nbasicConstraints=critical,CA:TRUE\nkeyUsage=critical,digitalSignature,keyCertSign\n')
        run('req','-x509','-newkey','rsa:2048','-nodes','-days','1','-config',config,'-keyout',ca_key,'-out',ca)
        wrong_key,wrong_ca=home/'untrusted.key',home/'untrusted.pem'
        run('req','-x509','-newkey','rsa:2048','-nodes','-days','1','-config',config,'-keyout',wrong_key,'-out',wrong_ca)
        server_key,server_cert,csr=home/'server.key',home/'server.pem',home/'server.csr'
        leaf=home/'leaf.cfg';leaf.write_text('subjectAltName=IP:127.0.0.1\nbasicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\n')
        run('req','-new','-newkey','rsa:2048','-nodes','-subj','/CN=localhost','-keyout',server_key,'-out',csr)
        run('x509','-req','-in',csr,'-CA',ca,'-CAkey',ca_key,'-CAcreateserial','-days','1','-extfile',leaf,'-out',server_cert)
        keys={kid:home/(kid+'.key') for kid in ('one','two')}
        for key in keys.values():run('genrsa','-out',key,'2048');key.chmod(0o600)
        first,second=jwk(keys['one'],'one'),jwk(keys['two'],'two')
        m.check(first['n']!=second['n'],'rotation fixture reused RSA key material')
        state={'keys':[first],'fetches':0,'metadataIssuer':None}
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*args):pass
            def do_GET(self):
                if self.path=='/jwks':state['fetches']+=1;value={'keys':state['keys']}
                else:value={'issuer':state['metadataIssuer'] or issuer,'jwks_uri':issuer+'/jwks'}
                body=json.dumps(value).encode();self.send_response(200);self.send_header('Content-Type','application/json');self.send_header('Content-Length',str(len(body)));self.end_headers();self.wfile.write(body)
        http=ThreadingHTTPServer(('127.0.0.1',0),Handler)
        context=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);context.load_cert_chain(server_cert,server_key)
        http.socket=context.wrap_socket(http.socket,server_side=True)
        issuer='https://127.0.0.1:'+str(http.server_port)
        thread=threading.Thread(target=http.serve_forever,daemon=True);thread.start()
        def token(kid='one',signer=None,**changes):
            claims={'iss':issuer,'aud':'fixture-resource','sub':'fixture-subject','exp':int(time.time())+300,'nbf':int(time.time())-1};claims.update(changes)
            data=(b64(json.dumps({'alg':'RS256','typ':'at+jwt','kid':kid}).encode())+'.'+b64(json.dumps(claims).encode())).encode()
            return data.decode()+'.'+b64(run('dgst','-sha256','-sign',keys[signer or kid],input=data))
        def options(root=ca,host='squad.example'):
            return dict(oauth=(issuer,token(),'fixture-resource','fixture-subject'),public_host=host,server_args=('--public-url','https://squad.example/mcp'),SSL_CERT_FILE=str(root))
        async def refused_entry(provider,label,needle,**settings):
            child=home/label;child.mkdir()
            server=m.Server(child,provider,'http',**settings)
            try:
                await server.__aenter__()
            except AssertionError as error:
                m.check(needle in str(error),'unexpected startup refusal for '+label+': '+str(error))
            else:
                await server.__aexit__(None,None,None)
                raise AssertionError('OAuth accepted '+label)
            m.check(server.process.returncode is not None and server.error_log.closed,'failed async entry leaked process/log')
            m.check(id(server) not in m.case_resources.LEASES,'failed async entry retained registry entry')
            m.NEGATIVE_CHECKS.append({'item':label,'seed':SEED,'observedRefusal':needle,'entryCleaned':True})
        try:
            async with m.Provider() as provider:
                await refused_entry(provider,'missing-ca-file','could not read MCP OAuth CA file',**options(home/'missing.pem'))
                malformed=home/'malformed.pem';malformed.write_text('seeded invalid PEM '+str(rng.randrange(10000)))
                await refused_entry(provider,'malformed-ca-file','invalid MCP OAuth CA file',**options(malformed))
                await refused_entry(provider,'untrusted-ca','could not fetch MCP OAuth provider metadata',**options(wrong_ca))
                state['metadataIssuer']=issuer+'/wrong-'+str(rng.randrange(10000))
                await refused_entry(provider,'wrong-discovery-issuer','issuer did not match configured issuer',**options())
                state['metadataIssuer']=None
                await refused_entry(provider,'failed-entry-after-binding','HTTP 403',**options(host='wrong.example'))
                initial_fetches=state['fetches']
                valid_home=home/'valid';valid_home.mkdir()
                async with m.Server(valid_home,provider,'http',**options()) as server:
                    await server.tool('squad_roster',{})
                    def request(bearer):
                        body=json.dumps({'jsonrpc':'2.0','id':42,'method':'initialize','params':{'protocolVersion':m.PROTOCOL,'capabilities':{},'clientInfo':{'name':'issuer-fixture','version':'1'}}}).encode()
                        url=server.url if server.url.endswith('/mcp') else server.url+'/mcp'
                        req=urllib.request.Request(url,data=body,headers={'Accept':'application/json, text/event-stream','Content-Type':'application/json','Host':'squad.example','Authorization':'Bearer '+bearer})
                        try:
                            with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(req,timeout=10) as response:return response.status,dict(response.headers),response.read()
                        except urllib.error.HTTPError as error:return error.code,dict(error.headers),error.read()
                    async def denied(label,bearer):
                        status,headers,body=await asyncio.to_thread(request,bearer)
                        challenge=next((v for k,v in headers.items() if k.lower()=='www-authenticate'),'')
                        m.check(status==401 and challenge.startswith('Bearer ') and 'resource_metadata=' in challenge,'user-visible OAuth refusal missing for '+label)
                        m.check(bearer.encode() not in body,'OAuth refusal echoed token')
                        m.NEGATIVE_CHECKS.append({'item':label,'seed':SEED,'status':status,'wwwAuthenticate':challenge})
                    for label,changes in [('wrong-token-issuer',{'iss':issuer+'/bad'}),('wrong-audience',{'aud':'bad-'+str(rng.randrange(10000))}),('wrong-subject',{'sub':'bad-owner'}),('expired-token',{'exp':int(time.time())-120}),('future-token',{'nbf':int(time.time())+300})]:
                        await denied(label,token(**changes))
                    parts=token().split('.');signature=bytearray(base64.urlsafe_b64decode(parts[2]+'=='));signature[rng.randrange(len(signature))]^=1;parts[2]=b64(signature)
                    await denied('tampered-signature','.'.join(parts))
                    state['keys']=[second]
                    await denied('old-key-relabeled-as-new','%s'%token('two',signer='one'))
                    status,_,body=await asyncio.to_thread(request,token('two'))
                    m.check(status==200 and b'serverInfo' in body,'genuinely rotated key not accepted')
                    await denied('retired-key',token('one'))
                    m.check(state['fetches']==initial_fetches+2,'rotation did not fetch exactly once')
                    m.check(not await provider.traffic(),'OAuth validation generated provider completions')
        finally:http.shutdown();http.server_close();thread.join()
