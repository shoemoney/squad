"""Capture and serve exactly one checksum-verified archive and its sidecar."""
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import re
import threading


class ArchiveSnapshot:
    def __init__(self, archive):
        self.archive = archive
        self.sidecar = archive.with_name(archive.name + '.sha256')
        self.body = archive.read_bytes()
        self.sidecar_body = self.sidecar.read_bytes()
        fields = self.sidecar_body.split()
        self.sha256 = hashlib.sha256(self.body).hexdigest()
        if (len(fields) != 2 or not re.fullmatch(rb'[0-9a-fA-F]{64}', fields[0])
                or fields[1].removeprefix(b'*') != archive.name.encode()
                or fields[0].decode().lower() != self.sha256):
            raise RuntimeError('archive SHA-256 mismatch (archive checksum mismatch)')
        self.assets = {archive.name: self.body, self.sidecar.name: self.sidecar_body}
        self.delivered = set()

    def serve(self):
        snapshot = self

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                name = self.path.removeprefix('/')
                if name not in snapshot.assets or not self.path.startswith('/'):
                    self.send_error(404)
                    return
                data = snapshot.assets[name]
                self.send_response(200)
                self.send_header('Content-Length', str(len(data)))
                self.end_headers()
                self.wfile.write(data)
                snapshot.delivered.add(name)

            def log_message(self, *_args):
                pass

        server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        return server, f'http://127.0.0.1:{server.server_port}'

    def recheck(self, require_delivery=False):
        if require_delivery and not set(self.assets) <= self.delivered:
            raise RuntimeError('installer did not fetch both pinned archive assets')
        if (hashlib.sha256(self.archive.read_bytes()).hexdigest() != self.sha256
                or self.sidecar.read_bytes() != self.sidecar_body):
            raise RuntimeError('pinned archive or sidecar changed during verification')
        return self.sha256

    def confirm_install(self, receipt):
        if receipt.is_symlink() or not receipt.is_file():
            raise RuntimeError('installer did not record the archive used for installation')
        if receipt.read_bytes() != (self.sha256 + '\n').encode('ascii'):
            raise RuntimeError('installer recorded a different archive SHA-256')
        self.recheck(require_delivery=True)
        return self.sha256
