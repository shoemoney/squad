"""The observer forwards real bodies and never retains authorization headers."""
import http.client
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import threading
import unittest
from recording_proxy import RecordingProxy


class Recorder(unittest.TestCase):
    def test_real_forwarding_and_quota_fault_without_header_capture(self):
        received = []
        class Upstream(BaseHTTPRequestHandler):
            def log_message(self, *args): pass
            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
                received.append(body)
                raw = json.dumps(body).encode()
                self.send_response(200); self.send_header('Content-Length',str(len(raw))); self.end_headers(); self.wfile.write(raw)
        server = ThreadingHTTPServer(('127.0.0.1',0),Upstream)
        thread = threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        try:
            with RecordingProxy(f'http://127.0.0.1:{server.server_port}/api/v1/') as proxy:
                payload = {'model':'fixture/member0','messages':[{'role':'user','content':'observer proof'}],'stream':True}
                def request():
                    connection = http.client.HTTPConnection('127.0.0.1',proxy.server.server_port,timeout=5)
                    connection.request('POST','/api/v1/chat/completions',json.dumps(payload),{'Authorization':'Bearer synthetic-private-header'})
                    response = connection.getresponse(); status,body=response.status,json.loads(response.read());connection.close();return status,body
                self.assertEqual(request(),(200,payload));self.assertEqual(received,[payload])
                self.assertEqual(proxy.records[0]['body'],payload);self.assertEqual(proxy.records[0]['status'],200)
                self.assertNotIn('synthetic-private-header',json.dumps(proxy.records))
                proxy.quota=True
                status,body=request();self.assertEqual(status,429)
                self.assertEqual(body['error']['metadata']['limit_source'],'openrouter_free_tier_daily')
                self.assertEqual(body['error']['metadata']['quota_reset_ms'],proxy.quota_reset_ms)
                self.assertEqual(len(received),1)
                self.assertEqual(proxy.records[-1]['status'],429)
        finally:
            server.shutdown();server.server_close();thread.join(timeout=5)


if __name__=='__main__':unittest.main()
