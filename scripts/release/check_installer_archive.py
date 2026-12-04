#!/usr/bin/env python3
"""Fail-closed standalone archive install/uninstall check; never builds or calls providers."""
import argparse
import functools
import hashlib
import http.server
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from installer_matrix_contracts import VERSION, version_matches


def digest(data):
    return hashlib.sha256(data).hexdigest()


def check(artifacts, installer, tag, target, source, report):
    report.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='squad-standalone-install-'))
    home = work / 'home'
    home.mkdir()
    (work / 'tmp').mkdir()
    binary = home / '.local/bin/squad'
    receipt = dict(status='FAIL', errors=[], empty_home_before=[], sandbox=str(work))
    server = None
    attempted = False
    env = dict(HOME=str(home), TMPDIR=str(work / 'tmp'), PATH='/usr/bin:/bin:/usr/sbin:/sbin', SHELL='/bin/bash',
               OPENROUTER_BASE_URL='http://127.0.0.1:9', SQUAD_CATALOG='off', SQUAD_PING='off')

    def run(arguments, name):
        with (report / name).open('w') as log:
            return subprocess.run(['/bin/bash', str(installer), *arguments], cwd=work,
                                  env=env, stdout=log, stderr=subprocess.STDOUT, timeout=120).returncode

    try:
        archive = artifacts / ('squad-cli-' + target + '.tar.xz')
        checksum = archive.with_name(archive.name + '.sha256').read_text().split()
        actual = digest(archive.read_bytes())
        if len(checksum) != 2 or not re.fullmatch('[0-9a-fA-F]{64}', checksum[0]) or checksum[1].lstrip('*') != archive.name or actual != checksum[0].lower():
            raise RuntimeError('archive checksum mismatch')
        receipt['archive_sha256'] = actual
        prefix = 'squad-cli-' + target + '/'
        with tarfile.open(archive, 'r:xz') as package:
            names = package.getnames()
            if len(names) != len(set(names)) or not package.getmember(prefix + 'squad').isfile():
                raise RuntimeError('archive binary must be a unique regular file')
            expected = digest(package.extractfile(prefix + 'squad').read())
            pin = json.load(package.extractfile(prefix + 'cli-inventory.json'))
        binding = pin['artifact']
        parsed = VERSION.fullmatch(binding['version'])
        if not re.fullmatch('[0-9a-f]{40}', source) or pin['source_commit'] != source or binding['sha256'] != expected or binding['target'] != target or not version_matches(binding['version'], tag) or not parsed or parsed['commit'] != source or parsed['target'] != target:
            raise RuntimeError('archive source/version/target/binary binding mismatch')
        receipt['expected_binary_sha256'] = expected

        class Handler(http.server.SimpleHTTPRequestHandler):
            def log_message(self, *args):
                pass

        server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Handler, directory=str(artifacts)))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        env['SQUAD_BASE_URL'] = 'http://127.0.0.1:' + str(server.server_port)
        attempted = True
        rc = run(['--version', tag, '--dir', str(binary.parent)], 'install.log')
        receipt['install_exit'] = rc
        if rc:
            raise RuntimeError('install exited ' + str(rc))
        actual = digest(binary.read_bytes())
        receipt['binary_sha256'] = actual
        if actual != expected:
            raise RuntimeError('installed binary hash differs from extracted archive binary')
        version = subprocess.check_output([str(binary), '--env-file', '/dev/null', '--version'],
                                          cwd=work, env=env, text=True, stderr=subprocess.STDOUT, timeout=30).strip()
        receipt['version'] = version
        if version != binding['version']:
            raise RuntimeError('installed version differs from archive binding')
    except Exception as error:
        receipt['errors'].append(str(error))
    finally:
        if attempted:
            try:
                rc = run(['--uninstall', '--dir', str(binary.parent)], 'uninstall.log')
                receipt['uninstall_exit'] = rc
                if rc:
                    receipt['errors'].append('uninstall exited ' + str(rc))
            except Exception as error:
                receipt['errors'].append('uninstall failed: ' + str(error))
        # Audit before removing the disposable sandbox: deletion cannot hide a failed uninstall.
        residue = [str(p.relative_to(work)) for p in work.rglob('*') if p.is_file() or p.is_symlink()]
        receipt['residue_scope'] = 'entire owned sandbox, including HOME, cwd and TMPDIR'
        receipt['files_after_uninstall'] = residue
        if residue:
            receipt['errors'].append('files remain after uninstall: ' + ', '.join(residue))
        if server:
            server.shutdown()
            server.server_close()
        shutil.rmtree(work)
        receipt['sandbox_removed'] = not work.exists()
        if not receipt['errors']:
            receipt['status'] = 'PASS'
        (report / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    return 0 if receipt['status'] == 'PASS' else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--artifacts-dir', required=True, type=Path)
    parser.add_argument('--installer', type=Path, default=Path(__file__).resolve().parents[2] / 'install.sh')
    parser.add_argument('--tag', required=True)
    parser.add_argument('--target', choices=('x86_64-unknown-linux-gnu', 'aarch64-apple-darwin'), required=True)
    parser.add_argument('--source-commit', required=True)
    parser.add_argument('--report', required=True, type=Path)
    args = parser.parse_args()
    rc = check(args.artifacts_dir.resolve(), args.installer.resolve(), args.tag, args.target, args.source_commit, args.report.resolve())
    print(('FAIL' if rc else 'PASS') + ': ' + str(args.report / 'receipt.json'))
    print('A — Inspect receipt and logs (recommended). B — Rerun after correcting failures. C — Exit.')
    return rc


if __name__ == '__main__':
    raise SystemExit(main())
