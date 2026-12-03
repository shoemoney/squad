#!/usr/bin/python3
"""Loopback-only proxy: pace fixture chat responses so UI progress can be read.
No content or prices are rewritten. The shipped mcp-free scenario provides free prices.
"""
import http.server, os, sys, time, urllib.request
base=sys.argv[1].rstrip('/')
first_patch_model=None
assert base.startswith('http://127.0.0.1:'), 'fixture proxy only accepts loopback'
class Handler(http.server.BaseHTTPRequestHandler):
 def log_message(self,*a): pass
 def do_GET(self): self.forward()
 def do_POST(self): self.forward()
 def forward(self):
  global first_patch_model
  body=self.rfile.read(int(self.headers.get('Content-Length','0'))) if self.command=='POST' else None
  req=urllib.request.Request(base+self.path,data=body,method=self.command,headers={'Content-Type':'application/json','Authorization':self.headers.get('Authorization','')})
  try:
   response=urllib.request.urlopen(req)
  except urllib.error.HTTPError as e: response=e
  data=response.read()
  if body and self.path.endswith('/chat/completions'):
   delay=float(os.environ.get('REC_PACE','0.65'))
   payload=__import__('json').loads(body); profile=os.environ.get('REC_PROFILE','')
   prompt=str(payload.get('messages',[]))
   if profile=='hero' and 'Tournament prompt and anonymized answers' in prompt: delay=9
   if profile=='themes':
    delay={'fixture/member0':1.0,'fixture/member1':6.2,'fixture/member2':10.4}.get(payload.get('model'),delay)
   if profile=='failover' and 'Rewrite the current best plan against every unresolved finding.' in prompt:
    if first_patch_model is None: first_patch_model=payload.get('model')
    if payload.get('model')!=first_patch_model: delay=9
   time.sleep(delay)
  self.send_response(response.status); self.send_header('Content-Type',response.headers.get('Content-Type','application/json')); self.send_header('Content-Length',str(len(data))); self.end_headers(); self.wfile.write(data)
server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
print(f'http://127.0.0.1:{server.server_port}/api/v1/',flush=True)
server.serve_forever()
