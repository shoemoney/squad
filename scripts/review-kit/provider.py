#!/usr/bin/env python3
"""Loopback adapter. Structured mode contracts always come from the repo fixture."""
import http.client
import http.server
import json
from pathlib import Path
import re
import subprocess as sp
import threading
import time

FIXTURES = Path(__file__).resolve().parents[2]/'docs/review-kit/fixtures'


class Provider:
    def __init__(self, binary, root, scenario):
        self.mode = 'happy'
        self.scenario = scenario
        self.requests = []
        self.proc_log = open(root/'provider.log', 'w+')
        self.proc = sp.Popen([str(binary), '--scenario', 'happy', '--members', '3'],
                             stdout=self.proc_log, env={'PATH': '/usr/bin:/bin'})
        deadline = time.monotonic()+15
        while time.monotonic() < deadline:
            self.proc_log.seek(0)
            exports = self.proc_log.read()
            match = re.search(r'http://127.0.0.1:(\d+)/api/v1/', exports)
            if match:
                break
            if self.proc.poll() is not None:
                raise RuntimeError('Offline Rust provider exited; inspect provider.log')
            time.sleep(.03)
        else:
            self.close()
            raise RuntimeError('Offline provider startup timed out')
        self.backend = int(match[1])
        self.exports = dict(re.findall(r'^export (\w+)=\x27?([^\x27\n]+)', exports, re.M))
        self.exports['SQUAD_MODEL_PERPLEXITY'] = 'fixture/member3'
        owner = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_GET(self):
                self.reply()

            def do_POST(self):
                self.reply()

            def reply(self):
                body = self.rfile.read(int(self.headers.get('Content-Length', 0)))
                value = json.loads(body) if body else {}
                completion = self.path.endswith('/chat/completions')
                stream = completion and value.get('stream', False)
                stamp = {'t': time.monotonic(), 'path': self.path, 'mode': owner.mode,
                         'model': value.get('model'), 'stream': stream}
                owner.requests.append(stamp)
                if stream and owner.mode == 'cancelled':
                    time.sleep(30)
                if stream and owner.mode == 'dropped':
                    self.connection.close()
                    stamp['status'] = 'connection-dropped'
                    return
                status = int(owner.mode) if stream and owner.mode in ('401', '429', '504') else 200
                content_type = 'application/json'
                if status != 200:
                    data = json.dumps({'error': {'code': status, 'message': f'Synthetic offline HTTP {status}'}}).encode()
                elif self.path.endswith('/models'):
                    name = 'refused' if owner.scenario == 'context-refused' else 'fits'
                    data = (FIXTURES/f'roster-{name}.json').read_bytes()
                else:
                    connection = http.client.HTTPConnection('127.0.0.1', owner.backend, timeout=60)
                    connection.request(self.command, self.path, body, {'Content-Type': 'application/json', 'Authorization': 'Bearer fixture-key'})
                    response = connection.getresponse()
                    status, content_type, data = response.status, response.getheader('Content-Type'), response.read()
                    connection.close()
                    # Only replace generic plan generation; preserve every structured judge,
                    # attack/revision/PRD contract supplied by mock_openrouter.
                    if stream and status == 200 and (b'SOURCE_' in data or b'CURRENT_TURN_' in data):
                        size = owner.scenario.removeprefix('large-') if owner.scenario.startswith('large-') else '74k' if owner.scenario == 'context-refused' else None
                        if size:
                            text = (FIXTURES/f'result-{size}.md').read_text()
                            data = ('data: '+json.dumps({'id':'review-fixture', 'choices':[{'index':0,'delta':{'content':text},'finish_reason':None}]})+'\n\n' +
                                    'data: '+json.dumps({'id':'review-fixture', 'choices':[{'index':0,'delta':{},'finish_reason':'stop'}],
                                                       'usage':{'prompt_tokens':10,'completion_tokens':len(text)//4,'cost':0.00001}})+'\n\ndata: [DONE]\n\n').encode()
                stamp['status'] = status
                try:
                    self.send_response(status)
                    self.send_header('Content-Type', content_type or 'application/json')
                    self.send_header('Content-Length', str(len(data)))
                    if status == 429:
                        self.send_header('Retry-After', '1')
                    self.send_header('Connection', 'close')
                    self.end_headers()
                    self.wfile.write(data)
                except (BrokenPipeError, ConnectionResetError):
                    pass

        self.server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.server.daemon_threads = True
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.exports['OPENROUTER_BASE_URL'] = f'http://127.0.0.1:{self.server.server_port}/api/v1/'

    def close(self):
        if hasattr(self, 'server'):
            self.server.shutdown()
            self.server.server_close()
            self.thread.join()
        self.proc.terminate()
        self.proc.wait(timeout=10)
        self.proc_log.close()
