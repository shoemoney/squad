#!/usr/bin/env python3
"""Fail-closed standalone archive install/uninstall check; never builds or calls providers."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from archive_snapshot import ArchiveSnapshot
from installer_matrix_contracts import VERSION, version_matches
from verify_release import unique_object


def digest(data):
    return hashlib.sha256(data).hexdigest()


def check(artifacts, installer, tag, target, source, report, inventory_pin):
    report.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='squad-standalone-install-'))
    home = work / 'home'
    home.mkdir()
    (work / 'tmp').mkdir()
    binary = home / '.local/bin/squad'
    receipt = dict(status='FAIL', errors=[], empty_home_before=[], sandbox=str(work))
    server = None
    attempted = False
    snapshot = None
    install_receipt = work / 'installer-archive.sha256'
    env = dict(HOME=str(home), TMPDIR=str(work / 'tmp'), PATH='/usr/bin:/bin:/usr/sbin:/sbin', SHELL='/bin/bash',
               OPENROUTER_BASE_URL='http://127.0.0.1:9', SQUAD_CATALOG='off', SQUAD_PING='off')

    def run(arguments, name):
        with (report / name).open('w') as log:
            return subprocess.run(['/bin/bash', str(installer), *arguments], cwd=work,
                                  env=env, stdout=log, stderr=subprocess.STDOUT, timeout=120).returncode

    try:
        archive = artifacts / ('squad-cli-' + target + '.tar.xz')
        snapshot = ArchiveSnapshot(archive)
        receipt['archive_name'] = archive.name
        receipt['archive_sha256'] = snapshot.sha256
        prefix = 'squad-cli-' + target + '/'
        with tarfile.open(fileobj=io.BytesIO(snapshot.body), mode='r:xz') as package:
            names = package.getnames()
            if len(names) != len(set(names)) or not package.getmember(prefix + 'squad').isfile():
                raise RuntimeError('archive binary must be a unique regular file')
            expected = digest(package.extractfile(prefix + 'squad').read())
            pin_member = package.getmember(prefix + 'cli-inventory.json')
            if not pin_member.isfile():
                raise RuntimeError('archive inventory pin must be a regular file')
            pin = json.load(package.extractfile(pin_member), object_pairs_hook=unique_object)
        expected_pin = json.loads(inventory_pin.read_text(), object_pairs_hook=unique_object)
        if {k: v for k, v in pin.items() if k != 'artifact'} != expected_pin:
            raise RuntimeError('packaged CLI inventory differs from independently prepared source pin')
        binding = pin['artifact']
        parsed = VERSION.fullmatch(binding['version'])
        if not re.fullmatch('[0-9a-f]{40}', source) or pin['source_commit'] != source or binding['sha256'] != expected or binding['target'] != target or not version_matches(binding['version'], tag, target) or not parsed or parsed['commit'] != source:
            raise RuntimeError('archive source/version/target/binary binding mismatch')
        receipt['expected_binary_sha256'] = expected

        server, env['SQUAD_BASE_URL'] = snapshot.serve()
        env['SQUAD_EXPECTED_ARCHIVE_SHA256'] = snapshot.sha256
        env['SQUAD_INSTALL_RECEIPT'] = str(install_receipt)
        attempted = True
        rc = run(['--version', tag, '--dir', str(binary.parent)], 'install.log')
        receipt['install_exit'] = rc
        if rc:
            raise RuntimeError('install exited ' + str(rc))
        receipt['installer_archive_sha256'] = snapshot.confirm_install(install_receipt)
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
        if install_receipt.is_file() and not install_receipt.is_symlink():
            # This evidence file is owned by the checker. Consume it before the
            # uninstall audit so an installer-created replacement is still residue.
            install_receipt.unlink()
        if attempted:
            try:
                rc = run(['--uninstall', '--dir', str(binary.parent)], 'uninstall.log')
                receipt['uninstall_exit'] = rc
                if rc:
                    receipt['errors'].append('uninstall exited ' + str(rc))
            except Exception as error:
                receipt['errors'].append('uninstall failed: ' + str(error))
        # Audit before removing the disposable sandbox: deletion cannot hide a failed uninstall.
        residue = [str(p.relative_to(work)) for p in work.rglob('*') if p.is_symlink() or not p.is_dir()]
        receipt['residue_scope'] = 'non-directory entries in owned HOME, cwd and TMPDIR'
        receipt['files_after_uninstall'] = residue
        if residue:
            receipt['errors'].append('files remain after uninstall: ' + ', '.join(residue))
        if server:
            server.shutdown()
            server.server_close()
        if snapshot is not None:
            try:
                receipt['archive_sha256_after'] = snapshot.recheck()
            except Exception as error:
                if str(error) not in receipt['errors']:
                    receipt['errors'].append(str(error))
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
    parser.add_argument('--inventory-pin', required=True, type=Path,
                        help='independently generated source inventory JSON, without artifact binding')
    parser.add_argument('--report', required=True, type=Path)
    args = parser.parse_args()
    rc = check(args.artifacts_dir.resolve(), args.installer.resolve(), args.tag, args.target, args.source_commit, args.report.resolve(), args.inventory_pin.resolve())
    print(('FAIL' if rc else 'PASS') + ': ' + str(args.report / 'receipt.json'))
    print('A — Inspect receipt and logs (recommended). B — Rerun after correcting failures. C — Exit.')
    return rc


if __name__ == '__main__':
    raise SystemExit(main())
