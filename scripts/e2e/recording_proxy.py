"""Owned loopback recorder for semantic CLI tests; never records HTTP headers."""
from contextlib import AbstractContextManager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import http.client
import json
import threading
import time
from urllib.parse import urlsplit


class FixtureEnvironment(dict):
    pass


class RecordingProxy(AbstractContextManager):
    def __init__(self, upstream):
        target = urlsplit(upstream)
        assert target.scheme == 'http' and target.hostname == '127.0.0.1'
        self.target = target
        self.records = []
        self.lock = threading.Lock()
        self.quota = False
        self.quota_reset_ms = (int(time.time()) + 3600) * 1000
        self.aliases = {}
        self.ping_delay = 0
        # A case may explicitly price an alias using its concrete fixture row.
        # Production still decides whether that held price admits a probe.
        self.catalog_aliases = {}
        owner = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_GET(self):
                self.forward()

            def do_POST(self):
                self.forward()

            def forward(self):
                raw = self.rfile.read(int(self.headers.get('Content-Length', 0)))
                try:
                    body = json.loads(raw) if raw else None
                except ValueError:
                    body = None
                record = dict(method=self.command, path=self.path, body=body, status=None)
                with owner.lock:
                    owner.records.append(record)
                try:
                    if owner.quota and self.path.endswith('/chat/completions') and body and body.get('stream'):
                        status = 429
                        content_type = 'application/json'
                        data = json.dumps({'error': {'code': 429, 'message': 'Account free-models-per-day quota exhausted',
                            'metadata': {'limit_source': 'openrouter_free_tier_daily', 'quota_reset_ms': owner.quota_reset_ms}}}).encode()
                    else:
                        if owner.ping_delay and owner.is_ping(record) and body.get('model') == 'fixture/member0':
                            time.sleep(owner.ping_delay)
                        connection = http.client.HTTPConnection(target.hostname, target.port, timeout=60)
                        try:
                            headers = {'Content-Type': self.headers.get('Content-Type', 'application/json')}
                            if self.headers.get('Authorization'):
                                headers['Authorization'] = self.headers['Authorization']
                            connection.request(self.command, self.path, raw or None, headers)
                            response = connection.getresponse()
                            status, content_type, data = response.status, response.getheader('Content-Type', 'application/json'), response.read()
                        finally:
                            connection.close()
                        if self.command == 'GET' and self.path == '/api/v1/models' and status == 200 and owner.catalog_aliases:
                            catalog = json.loads(data)
                            models = {row['id']: row for row in catalog['data']}
                            for alias, concrete in owner.catalog_aliases.items():
                                catalog['data'].append(dict(models[concrete], id=alias))
                            data = json.dumps(catalog).encode()
                    record['status'] = status
                    self.send_response(status)
                    self.send_header('Content-Type', content_type)
                    self.send_header('Content-Length', str(len(data)))
                    self.end_headers()
                    self.wfile.write(data)
                except (OSError, http.client.HTTPException) as error:
                    record['transportError'] = type(error).__name__

        self.server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.server.daemon_threads = True
        self.thread = threading.Thread(target=self.server.serve_forever, kwargs={'poll_interval': .05}, daemon=True)
        self.base = f'http://127.0.0.1:{self.server.server_port}/api/v1/'

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *args):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)

    @staticmethod
    def is_ping(record):
        body = record.get('body') or {}
        messages = body.get('messages') or []
        return body.get('stream') is False and messages and messages[0].get('content', '').startswith('Answer with one word')

    def since(self, start=0):
        with self.lock:
            return list(self.records[start:])
