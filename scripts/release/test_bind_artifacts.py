import hashlib
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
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
            self.assertEqual(bind.replace_hashes({'assets':[old]},replacements),{'assets':[new]})
            with self.assertRaises(RuntimeError):bind.bind_archive(archive,'v1.0.0',lambda _:'squad 1.0.0 (commit '+'2'*40+'; built now; target '+target+')')
