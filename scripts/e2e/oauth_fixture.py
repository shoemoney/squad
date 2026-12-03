"""Private HTTPS issuer; all keys and certificates are throwaway test material."""
import asyncio
import base64
import json
from pathlib import Path
import ssl
import subprocess
import tempfile
import threading
import time
import urllib.request
import urllib.error
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def b64(value):
    return base64.urlsafe_b64encode(value).rstrip(b'=').decode()


async def oauth_case(m):
    with tempfile.TemporaryDirectory(prefix='squad-oauth-') as directory:
        home = Path(directory)
        key, cert = home/'issuer.key', home/'issuer.pem'
        config = home/'cert.cfg'
        config.write_text('[req]\ndistinguished_name=dn\nx509_extensions=ext\nprompt=no\n[dn]\nCN=localhost\n[ext]\nsubjectAltName=IP:127.0.0.1\nbasicConstraints=critical,CA:TRUE\nkeyUsage=critical,digitalSignature,keyCertSign\n')
        subprocess.run(['openssl','req','-x509','-newkey','rsa:2048','-nodes','-days','1','-config',str(config),'-keyout',str(key),'-out',str(cert)],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        key.chmod(0o600)
        modulus = subprocess.check_output(['openssl','rsa','-in',str(key),'-modulus','-noout'],stderr=subprocess.DEVNULL).decode().strip().split('=',1)[1]
        jwk = {'kty':'RSA','alg':'RS256','use':'sig','kid':'one','n':b64(bytes.fromhex(modulus)),'e':'AQAB'}
        state = {'keys':[jwk], 'fetches':0}
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*args):
                pass
            def do_GET(self):
                if self.path == '/jwks':
                    state['fetches'] += 1
                    value = {'keys':state['keys']}
                else:
                    value = {'issuer':issuer,'jwks_uri':issuer+'/jwks'}
                body=json.dumps(value).encode()
                self.send_response(200);self.send_header('Content-Type','application/json');self.send_header('Content-Length',str(len(body)));self.end_headers();self.wfile.write(body)
        http = ThreadingHTTPServer(('127.0.0.1',0),Handler)
        context=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);context.load_cert_chain(cert,key)
        http.socket=context.wrap_socket(http.socket,server_side=True)
        issuer='https://127.0.0.1:'+str(http.server_port)
        thread=threading.Thread(target=http.serve_forever,daemon=True);thread.start()
        def token(kid='one',**changes):
            claims={'iss':issuer,'aud':'squad','sub':'owner','exp':int(time.time())+300,'nbf':int(time.time())-1};claims.update(changes)
            data=(b64(json.dumps({'alg':'RS256','typ':'at+jwt','kid':kid}).encode())+'.'+b64(json.dumps(claims).encode())).encode()
            signature=subprocess.check_output(['openssl','dgst','-sha256','-sign',str(key)],input=data,stderr=subprocess.DEVNULL)
            return data.decode()+'.'+b64(signature)
        try:
            async with m.Provider() as provider, m.Server(home,provider,'http',oauth=(issuer,token()),public_host='squad.example',server_args=('--public-url','https://squad.example/mcp'),SSL_CERT_FILE=str(cert)) as server:
                await server.tool('squad_roster',{})
                def request(bearer):
                    body=json.dumps({'jsonrpc':'2.0','id':42,'method':'initialize','params':{'protocolVersion':m.PROTOCOL,'capabilities':{},'clientInfo':{'name':'issuer-fixture','version':'1'}}}).encode()
                    req=urllib.request.Request(server.url+'/mcp' if not server.url.endswith('/mcp') else server.url,data=body,headers={'Accept':'application/json, text/event-stream','Content-Type':'application/json','Host':'squad.example','Authorization':'Bearer '+bearer})
                    try:
                        with urllib.request.urlopen(req,timeout=10) as response:return response.status,response.read()
                    except urllib.error.HTTPError as error:return error.code,error.read()
                for changes in ({'iss':issuer+'/wrong'},{'aud':'other'},{'sub':'other'},{'exp':int(time.time())-120},{'nbf':int(time.time())+300}):
                    status,_=await asyncio.to_thread(request,token(**changes));m.check(status==401,'OAuth accepted invalid signed claims: '+str(changes))
                status,_=await asyncio.to_thread(request,'invalid.jwt.signature');m.check(status==401,'OAuth accepted hostile token')
                state['keys']=[{**jwk,'kid':'two'}]
                status,body=await asyncio.to_thread(request,token('two'));m.check(status==200 and b'serverInfo' in body,'rotated key not accepted')
                m.check(state['fetches']==2,'JWKS rotation did not fetch exactly once')
                m.check(not await provider.traffic(),'OAuth validation generated provider completions')
        finally:
            http.shutdown();http.server_close();thread.join()
