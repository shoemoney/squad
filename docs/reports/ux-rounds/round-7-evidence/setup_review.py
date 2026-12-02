from native_review import *
import http.server, http.client, threading, traceback

def setup(size,name=None):
    c=Native(name or 'setup-complete-'+size,size,no_key=True)
    mode={'bad':True}
    class Proxy(http.server.BaseHTTPRequestHandler):
        def log_message(self,*args): pass
        def do_GET(self): self.reply()
        def do_POST(self): self.reply()
        def reply(self):
            body=self.rfile.read(int(self.headers.get('Content-Length',0)))
            status=200
            if self.path.endswith('/key'):
                status=401 if mode['bad'] else 200
                data=json.dumps({'error':{'message':'Synthetic rejected credential'}} if mode['bad'] else {'data':{'is_free_tier':False,'limit_remaining':100}}).encode(); content='application/json'
            elif self.path=='/hints':
                data=json.dumps({'schema_version':1,'models':{f'fixture/member{i}':{'order':i,'recommended_judge':i==0} for i in range(3)}}).encode(); content='application/json'
            elif self.path.endswith('/models'):
                rows=json.loads((ROOT/'docs/review-kit/fixtures/roster-fits.json').read_text())
                for row in rows['data']:
                    row['pricing']={'prompt':'0','completion':'0'}
                    row['supported_parameters']=['tools','response_format']
                data=json.dumps(rows).encode(); content='application/json'
            else:
                con=http.client.HTTPConnection('127.0.0.1',c.provider.backend,timeout=30)
                con.request(self.command,self.path,body,{'Content-Type':'application/json','Authorization':'Bearer synthetic-review'})
                response=con.getresponse(); status=response.status; content=response.getheader('Content-Type'); data=response.read(); con.close()
            c.emit({'type':'setup-http','path':self.path,'status':status})
            self.send_response(status); self.send_header('Content-Type',content); self.send_header('Content-Length',str(len(data))); self.end_headers(); self.wfile.write(data)
    server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Proxy); server.daemon_threads=True
    thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
    base=f'http://127.0.0.1:{server.server_port}'
    c.extra={'OPENROUTER_BASE_URL':base+'/api/v1/','SQUAD_TEST_CATALOG_MODELS_URL':base+'/api/v1/models','SQUAD_TEST_CATALOG_HINTS_URL':base+'/hints','SSH_CONNECTION':'synthetic-review'}
    try:
        c.launch(); c.wait(lambda t:'key' in t.lower(),20); c.shot('no-key')
        c.send('?',label='no-key-help'); c.send('F1',label='no-key-f1')
        c.send('Enter',label='empty-key'); c.send(text='synthetic-review',label='masked-key'); c.send('Enter',label='bad-key')
        c.send('?',label='bad-key-help'); c.send('o',label='browser-fallback')
        mode['bad']=False
        c.send(text='synthetic-review',label='replacement-masked'); c.send('Enter',label='good-key')
        c.wait(lambda t:'scan' in t.lower(),20); c.shot('scan-consent')
        c.send('?',label='scan-consent-help'); c.send('Tab',label='help-index-key'); c.send('g',label='help-global-key'); c.send('Escape',label='scan-consent-help-close')
        c.send('Enter',label='free-default'); time.sleep(2); c.shot('model-picker'); c.send('?',label='picker-help'); c.send('F1',label='picker-f1')
        c.send('f',label='select-free'); c.send('Enter',label='save-setup'); time.sleep(2); c.shot('setup-handoff')
        c.send('C-c',label='quit')
    except Exception:
        (c.out/'error.txt').write_text(traceback.format_exc()); c.shot('unreached')
    finally: server.shutdown(); server.server_close(); c.close()

if __name__=='__main__':
    for size in ['80x24','120x36']: setup(size)
