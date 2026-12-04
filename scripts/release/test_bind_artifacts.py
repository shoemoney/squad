import hashlib
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import bind_artifacts as bind

class Binding(unittest.TestCase):
    def test_archive_final_binary_pin_and_sidecar_updated(self):
        target='aarch64-apple-darwin';commit='1'*40
        version='squad 1.0.0 (commit '+commit+'; built now; target '+target+')'
        with tempfile.TemporaryDirectory() as directory:
            archive=Path(directory)/('squad-cli-'+target+'.tar.xz')
            binary=b'compiled-artifact-fixture'
            with tarfile.open(archive,'w:xz') as package:
                for name,body in [('squad',binary),('cli-inventory.json',json.dumps(dict(source_commit=commit,ids=['one'])).encode())]:
                    member=tarfile.TarInfo('squad-cli-'+target+'/'+name);member.size=len(body);package.addfile(member,io.BytesIO(body))
            old=hashlib.sha256(archive.read_bytes()).hexdigest()
            replacements=bind.bind_archive(archive,'v1.0.0',lambda _:version)
            new=hashlib.sha256(archive.read_bytes()).hexdigest()
            self.assertEqual(replacements[old],new)
            self.assertEqual(archive.with_name(archive.name+'.sha256').read_text().split()[0],new)
            with tarfile.open(archive,'r:xz') as package:
                self.assertEqual(package.extractfile('squad-cli-'+target+'/squad').read(),binary)
                pin=json.load(package.extractfile('squad-cli-'+target+'/cli-inventory.json'))
            self.assertEqual(pin['artifact'],dict(sha256=hashlib.sha256(binary).hexdigest(),version=version,target=target))
            with self.assertRaises(RuntimeError):bind.bind_archive(archive,'v1.0.0',lambda _:'squad 1.0.0 (commit '+'2'*40+'; built now; target '+target+')')

    def test_manifest_validation_is_before_archive_mutation(self):
        target = 'x86_64-unknown-linux-gnu'
        commit = '1' * 40
        version = f'squad 1.0.0 (commit {commit}; built now; target {target})'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / f'squad-cli-{target}.tar.xz'
            with tarfile.open(archive, 'w:xz') as package:
                for name, body in [('squad', b'fixture'), ('cli-inventory.json', json.dumps({'source_commit': commit}).encode())]:
                    member = tarfile.TarInfo(f'squad-cli-{target}/' + name)
                    member.size = len(body)
                    package.addfile(member, io.BytesIO(body))
            before = archive.read_bytes()
            digest = bind.sha(before)
            sidecar = archive.with_name(archive.name + '.sha256')
            sidecar.write_text(digest + '  ' + archive.name + '\n')
            original_sidecar = sidecar.read_bytes()
            # cargo-dist 0.34's real artifact map, including a separate checksum
            # artifact with no checksums field, as captured by the Linux rehearsal.
            value = {'artifacts': {
                archive.name: {'name': archive.name, 'kind': 'executable-zip',
                    'target_triples': [target], 'path': str(archive),
                    'checksum': sidecar.name, 'checksums': {'sha256': digest}},
                sidecar.name: {'name': sidecar.name, 'kind': 'checksum',
                    'target_triples': [target], 'path': str(sidecar)},
            }, 'unrelated': digest}
            manifest = root / 'manifest.json'
            import copy
            invalid = []
            stale = copy.deepcopy(value)
            stale['artifacts'][archive.name]['checksums']['sha256'] = '0' * 64
            invalid.append(stale)
            unrelated = copy.deepcopy(value)
            unrelated['artifacts'] = {'other.tar.xz': unrelated['artifacts'][archive.name]}
            invalid.append(unrelated)
            for field, wrong in [('path', str(root / 'other.tar.xz')), ('name', 'other.tar.xz'),
                                 ('kind', 'checksum'), ('target_triples', ['aarch64-apple-darwin']),
                                 ('checksum', 'other.sha256'), ('checksums', {})]:
                malformed = copy.deepcopy(value)
                malformed['artifacts'][archive.name][field] = wrong
                invalid.append(malformed)
            misplaced = copy.deepcopy(value)
            misplaced['artifacts'][sidecar.name]['path'] = str(root / 'other.sha256')
            invalid.append(misplaced)
            missing_sidecar = copy.deepcopy(value)
            del missing_sidecar['artifacts'][sidecar.name]
            invalid.append(missing_sidecar)
            for malformed in invalid:
                with self.subTest(manifest=malformed):
                    manifest.write_text(json.dumps(malformed))
                    old_manifest = manifest.read_bytes()
                    with self.assertRaises(RuntimeError):
                        bind.bind_archives([archive], 'v1.0.0', manifest, probe_version=lambda _: version)
                    self.assertEqual(archive.read_bytes(), before)
                    self.assertEqual(sidecar.read_bytes(), original_sidecar)
                    self.assertEqual(manifest.read_bytes(), old_manifest)
            manifest.write_text(json.dumps(value))
            bind.bind_archives([archive], 'v1.0.0', manifest, probe_version=lambda _: version)
            updated = json.loads(manifest.read_text())
            self.assertEqual(updated['artifacts'][archive.name]['checksums']['sha256'], bind.sha(archive.read_bytes()))
            self.assertEqual(updated['unrelated'], digest)
            self.assertNotEqual(archive.read_bytes(), before)
            bind.validate_manifest(updated, [archive])

    def test_multiple_archives_can_retry_with_original_manifest(self):
        commit = '1' * 40
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root / 'manifest.json'
            archives = []
            artifacts = {}
            for target in bind.TARGETS:
                prefix = 'squad-cli-' + target
                archive = root / (prefix + '.tar.xz')
                archives.append(archive)
                with tarfile.open(archive, 'w:xz') as package:
                    for name, body in [('squad', target.encode()),
                                       ('cli-inventory.json', json.dumps({'source_commit': commit}).encode())]:
                        member = tarfile.TarInfo(prefix + '/' + name)
                        member.size = len(body)
                        package.addfile(member, io.BytesIO(body))
                digest = bind.sha(archive.read_bytes())
                sidecar = archive.with_name(archive.name + '.sha256')
                sidecar.write_text(digest + '  ' + archive.name + '\n')
                artifacts[archive.name] = dict(
                    name=archive.name, kind='executable-zip', target_triples=[target],
                    path=str(archive), checksum=sidecar.name, checksums={'sha256': digest})
                artifacts[sidecar.name] = dict(
                    name=sidecar.name, kind='checksum', target_triples=[target],
                    path=str(sidecar), checksums={'sha256': bind.sha(sidecar.read_bytes())})
            manifest.write_text(json.dumps({'artifacts': artifacts}))
            original = {path: path.read_bytes() for path in root.iterdir()}

            def correct_version(binary):
                return f'squad 1.0.0 (commit {commit}; built now; target {binary.read_text()})'

            def fail_second_probe(binary):
                if binary.read_text() == bind.TARGETS[1]:
                    raise RuntimeError('second target probe failed')
                return correct_version(binary)

            with self.assertRaisesRegex(RuntimeError, 'second target probe failed'):
                bind.bind_archives(archives, 'v1.0.0', manifest, probe_version=fail_second_probe)
            self.assertEqual({path: path.read_bytes() for path in root.iterdir()}, original)

            replace = bind.os.replace

            def fail_second_archive(source, destination):
                if destination == archives[1]:
                    raise OSError('second archive replacement failed')
                replace(source, destination)

            with patch.object(bind.os, 'replace', side_effect=fail_second_archive):
                with self.assertRaisesRegex(OSError, 'second archive replacement failed'):
                    bind.bind_archives(archives, 'v1.0.0', manifest, probe_version=correct_version)
            self.assertEqual({path: path.read_bytes() for path in root.iterdir()}, original)

            bind.bind_archives(archives, 'v1.0.0', manifest, probe_version=correct_version)
            bind.validate_manifest(json.loads(manifest.read_text()), archives)
            self.assertTrue(all(path.read_bytes() != original[path] for path in archives))
