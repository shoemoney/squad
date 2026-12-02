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


def fixture_reply(text):
    return ('data: '+json.dumps({'id':'review-fixture', 'choices':[{'index':0,'delta':{'content':text},'finish_reason':None}]})+'\n\n' +
            'data: '+json.dumps({'id':'review-fixture', 'choices':[{'index':0,'delta':{},'finish_reason':'stop'}],
                               'usage':{'prompt_tokens':10,'completion_tokens':len(text)//4,'cost':0.00001}})+'\n\ndata: [DONE]\n\n').encode()


def review_prose(data):
    """Replace test-only prose sentinels, preserving structured contract keys/refs."""
    chunks = []
    for line in data.decode().splitlines():
        if line.startswith('data: ') and line != 'data: [DONE]':
            for choice in json.loads(line[6:]).get('choices', []):
                chunks.append(choice.get('delta', {}).get('content', ''))
    if not chunks:
        return data
    def prose(value):
        if isinstance(value, dict):
            return {key: prose(item) for key, item in value.items()}
        if isinstance(value, list):
            return [prose(item) for item in value]
        if not isinstance(value, str):
            return value
        if value.startswith('SOURCE_'):
            return 'Deploy a public status page with a bounded request queue, outage alerts and persistent history. Verify recovery with a simulated outage before launch.'
        if value.startswith('CURRENT_TURN_'):
            return 'Use SQLite for a small team: keep operations simple, test backups and revisit PostgreSQL when concurrent writes require it.'
        if re.fullmatch(r'TABLE_\d+_ONLY round \d+', value):
            return 'Offer predictable payment in exchange for reliable delivery.'
        if re.fullmatch(r'SECRET_BRIEF_\d+', value):
            return 'Supplier representative'
        if re.fullmatch(r'HIDDEN_CONSTRAINT_\d+', value):
            return 'Payment must cover operating costs'
        return {'PRIVATE_BATNA_42': 'Use another supplier',
                'PRIVATE_LIMIT_17': '120',
                'STRATEGY_ONLY protect fallback': 'Protect the fallback supplier option',
                'PRIVATE_SCORE_REASON': 'The argument addresses feasibility and tradeoffs'}.get(value, value)
    text = ''.join(chunks)
    try:
        text = json.dumps(prose(json.loads(text)))
    except ValueError:
        text = prose(text)
    return fixture_reply(text)


def large_plan(scenario):
    size = scenario.removeprefix('large-')
    limit = {'32k':15872, '64k':32000, '74k':32700}[size]
    text = (FIXTURES/f'result-{size}.md').read_text()[:limit]
    # The production 8192-token / 32768-byte allowance remains unchanged.
    assert len(json.dumps(text, ensure_ascii=False).encode()) <= 32768
    return text


def large_ranking(data):
    chunks = []
    for line in data.decode().splitlines():
        if line.startswith('data: ') and line != 'data: [DONE]':
            value = json.loads(line[6:])
            for choice in value.get('choices', []):
                chunks.append(choice.get('delta', {}).get('content', ''))
    try:
        value = json.loads(''.join(chunks))
    except (ValueError, TypeError):
        return None
    rows = value.get('ranking') if isinstance(value, dict) else None
    if not isinstance(rows, list) or not rows or not all(isinstance(row, dict) and 'label' in row and 'critique' in row for row in rows):
        return None
    critique = ('Verify the bounded queue, retained evidence and measurable recovery checks. '*20)[:1022]
    assert len(json.dumps(critique).encode()) <= 1024
    for row in rows:
        row['critique'] = critique
    return json.dumps(value)


class Provider:
    def __init__(self, binary, root, scenario):
        self.mode = 'happy'
        self.review_kind = None
        self.scenario = scenario
        self.requests = []
        self.closing = threading.Event()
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
                    owner.closing.wait(30)
                    self.connection.close()
                    stamp['status'] = 'cancelled-fixture-stream'
                    return
                if stream and owner.mode == 'dropped':
                    self.connection.close()
                    stamp['status'] = 'connection-dropped'
                    return
                member_fault = stream and value.get('model') == 'fixture/member0'
                status = int(owner.mode) if stream and owner.mode in ('401', '429', '504') else 200
                if member_fault and owner.mode == 'member-429':
                    status = 429
                content_type = 'application/json'
                if status != 200:
                    data = json.dumps({'error': {'code': status, 'message': f'Synthetic offline HTTP {status}'}}).encode()
                elif member_fault and owner.mode == 'member-format':
                    content_type = 'text/event-stream'
                    # Free-prose modes have no member JSON schema to violate.
                    # Exercise a malformed provider event there; structured modes
                    # receive valid SSE containing an invalid contract response.
                    if owner.review_kind in ('tournament', 'debate'):
                        data = b'data: {invalid-json\n\ndata: [DONE]\n\n'
                    else:
                        data = fixture_reply('This response does not match the requested format.')
                elif self.path.endswith('/models'):
                    name = 'refused' if owner.scenario == 'context-refused' else 'fits'
                    data = (FIXTURES/f'roster-{name}.json').read_bytes()
                else:
                    connection = http.client.HTTPConnection('127.0.0.1', owner.backend, timeout=60)
                    connection.request(self.command, self.path, body, {'Content-Type': 'application/json', 'Authorization': 'Bearer fixture-key'})
                    response = connection.getresponse()
                    status, content_type, data = response.status, response.getheader('Content-Type'), response.read()
                    connection.close()
                    if stream and status == 200 and owner.scenario == 'modes-a':
                        data = review_prose(data)
                    # Valid bounded plans plus long valid ranking critiques make
                    # a genuinely large saved result without relaxing app limits.
                    if stream and status == 200 and owner.scenario.startswith('large-'):
                        if b'SOURCE_' in data or b'CURRENT_TURN_' in data:
                            text = large_plan(owner.scenario)
                            stamp['fixture_answer_bytes'] = len(text.encode())
                            stamp['fixture_answer_encoded_bytes'] = len(json.dumps(text,ensure_ascii=False).encode())
                            data = fixture_reply(text)
                        elif owner.scenario == 'large-74k':
                            ranking = large_ranking(data)
                            if ranking is not None:
                                stamp['fixture_critique_encoded_bytes'] = 1024
                                data = fixture_reply(ranking)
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
        self.closing.set()
        if hasattr(self, 'server'):
            self.server.shutdown()
            self.server.server_close()
            self.thread.join()
        self.proc.terminate()
        self.proc.wait(timeout=10)
        self.proc_log.close()
