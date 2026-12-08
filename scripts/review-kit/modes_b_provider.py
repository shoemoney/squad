"""Mode B fault adapter: fail one concrete member, retain healthy peers."""
import http.client
import io
import json
import time
from provider import Provider, fixture_reply

class ModeProvider(Provider):
    def __init__(self, binary, root):
        super().__init__(binary, root, 'happy')
        self.fault='none'
        original=self.server.RequestHandlerClass.reply
        owner=self
        def reply(handler):
            body=handler.rfile.read(int(handler.headers.get('Content-Length',0)))
            handler.rfile=io.BytesIO(body)
            value=json.loads(body) if body else {}
            stream=value.get('stream',False)
            if stream and owner.fault=='cancel':
                owner.requests.append(dict(t=time.monotonic(),path=handler.path,model=value.get('model'),stream=True,status='delayed',fault='cancel'))
                time.sleep(30)
            if stream and owner.fault in ('rate','format') and value.get('model')=='fixture/member0':
                status=429 if owner.fault=='rate' else 200
                owner.requests.append(dict(t=time.monotonic(),path=handler.path,model=value['model'],stream=True,status=status,fault=owner.fault))
                data=json.dumps({'error':{'code':429,'message':'Synthetic member rate limit'}}).encode() if status==429 else fixture_reply('Malformed member response')
                try:
                    handler.send_response(status)
                    handler.send_header('Content-Type','application/json' if status==429 else 'text/event-stream')
                    handler.send_header('Content-Length',str(len(data)))
                    handler.send_header('Retry-After','1')
                    handler.send_header('Connection','close')
                    handler.end_headers();handler.wfile.write(data)
                except (BrokenPipeError,ConnectionResetError):pass
                return
            if not stream:
                return original(handler)
            time.sleep(.08)
            connection=http.client.HTTPConnection('127.0.0.1',owner.backend,timeout=60)
            connection.request(handler.command,handler.path,body,{'Content-Type':'application/json','Authorization':'Bearer fixture-key'})
            response=connection.getresponse();status=response.status;data=response.read();connection.close()
            # Initial prose in this review is a document, rather than identity sentinels
            # used by the underlying engine isolation tests.
            if b'SOURCE_fixture/' in data or b'CURRENT_TURN_fixture/' in data:
                data=fixture_reply('Keep jobs in a bounded queue. Authenticate requests, retry failed jobs, and retain a daily backup.')
            owner.requests.append(dict(t=time.monotonic(),path=handler.path,model=value.get('model'),stream=True,status=status))
            try:
                handler.send_response(status)
                handler.send_header('Content-Type','text/event-stream')
                handler.send_header('Content-Length',str(len(data)))
                handler.send_header('Connection','close')
                handler.end_headers();handler.wfile.write(data)
            except (BrokenPipeError,ConnectionResetError):pass
        self.server.RequestHandlerClass.reply=reply
