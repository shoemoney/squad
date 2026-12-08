"""Pinned candidate identity shared by runners and evidence collection."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


def digest(path):
    checksum = hashlib.sha256()
    with Path(path).open('rb') as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b''):
            checksum.update(chunk)
    return checksum.hexdigest()


class IdentityError(AssertionError):
    pass


class Artifact:
    def __init__(self, binary, supplied=None, source_commit=None):
        self.temporary = None
        self.signatures = {}
        if supplied:
            self.identity = dict(supplied)
            if Path(binary).resolve() != Path(self.identity['executionBinary']).resolve():
                raise IdentityError('candidate path differs from the pinned execution copy')
        else:
            original = str(Path(binary).resolve())
            checksum = digest(original)
            self.temporary = tempfile.TemporaryDirectory(prefix='squad-pinned-artifact-')
            home = Path(self.temporary.name) / 'home'; home.mkdir()
            version = subprocess.run([original, '--version'], env=dict(PATH=os.defpath, HOME=str(home),
                                     TERM='dumb', NO_COLOR='1', SQUAD_PING='off', SQUAD_CATALOG='off'),
                                     cwd=home, capture_output=True, text=True, timeout=15)
            if version.returncode != 0 or digest(original) != checksum:
                raise IdentityError('candidate changed or --version failed during identity capture')
            embedded = re.search(r'commit ([0-9a-f]{40})\b', version.stdout)
            supplied_commit = source_commit or os.environ.get('SQUAD_SOURCE_COMMIT')
            commit = embedded[1] if embedded else supplied_commit
            if commit and not re.fullmatch('[0-9a-f]{40}', commit):
                raise IdentityError('source commit must be a full lowercase SHA-1')
            if embedded and supplied_commit and embedded[1] != supplied_commit:
                raise IdentityError('supplied source commit differs from embedded identity')
            execution = Path(self.temporary.name).resolve() / 'squad'
            shutil.copy2(original, execution); execution.chmod(0o500)
            self.identity = dict(binary=original, executionBinary=str(execution), binarySha256=checksum,
                                 binaryVersion=version.stdout.strip(), sourceCommit=commit,
                                 sourceCommitOrigin='embedded' if embedded else 'caller-supplied' if commit else 'unavailable',
                                 identityValid=True)
        self.verify()

    def verify(self, full=True):
        for field in ('binary', 'executionBinary'):
            try:
                stat = Path(self.identity[field]).stat()
                signature = (stat.st_ino, stat.st_size, stat.st_mtime_ns, stat.st_ctime_ns)
                valid = (not full and self.signatures.get(field) == signature) or digest(self.identity[field]) == self.identity['binarySha256']
            except OSError:
                valid = False
            if not valid:
                self.identity['identityValid'] = False
                raise IdentityError('candidate SHA-256 changed during the run: ' + field)
            self.signatures[field] = signature

    @property
    def execution(self):
        return self.identity['executionBinary']

    def close(self):
        if self.temporary:
            self.temporary.cleanup()


def identity_key(result):
    header = result.get('identity', result)
    required = ('binarySha256', 'binaryVersion', 'sourceCommit')
    if not header.get('identityValid') or not header.get('binarySha256') or not header.get('binaryVersion'):
        raise IdentityError('result has no valid start-of-run binary identity')
    return tuple(header.get(key) for key in required)


def load_identity(path):
    return json.loads(Path(path).read_text())
