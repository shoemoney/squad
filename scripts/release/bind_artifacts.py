#!/usr/bin/env python3
"""Bind the final compiled executable to its source inventory, then rechecksum."""
import argparse
import copy
from contextlib import ExitStack
import hashlib
import io
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tarfile
import tempfile

from verify_release import development_identity, unique_object

TARGETS=('aarch64-apple-darwin','x86_64-unknown-linux-gnu')
def sha(data):return hashlib.sha256(data).hexdigest()

def probe(binary):
    return subprocess.check_output([str(binary),'--version'],cwd=binary.parent,
        env=dict(HOME=str(binary.parent),PATH='/usr/bin:/bin:/usr/sbin:/sbin'),text=True,stderr=subprocess.STDOUT,timeout=30).strip()

def bind_archive(path,tag,probe_version=probe,source_pin=None):
    return bind_archives([path], tag, source_pin=source_pin, probe_version=probe_version)


def stage_archive(path, output, tag, probe_version, source_pin):
    target=next((t for t in TARGETS if path.name=='squad-cli-'+t+'.tar.xz'),None)
    if target is None:raise RuntimeError('unsupported archive '+path.name)
    prefix='squad-cli-'+target+'/'
    old_archive=path.read_bytes()
    with tarfile.open(fileobj=io.BytesIO(old_archive),mode='r:xz') as archive:
        members=archive.getmembers()
        names=[m.name for m in members]
        if len(names)!=len(set(names)):raise RuntimeError('duplicate archive members')
        binary_member=archive.getmember(prefix+'squad')
        try:pin_member=archive.getmember(prefix+'cli-inventory.json')
        except KeyError:
            if source_pin is None:raise RuntimeError('source inventory pin missing from compiled archive')
            pin_member=tarfile.TarInfo(prefix+'cli-inventory.json');pin_member.mode=0o644;pin_member.mtime=binary_member.mtime
            members.append(pin_member)
        if not binary_member.isfile() or not pin_member.isfile():raise RuntimeError('binary/pin must be regular files')
        binary=archive.extractfile(binary_member).read()
        pin=json.loads(source_pin.read_text() if source_pin is not None else archive.extractfile(pin_member).read(),object_pairs_hook=unique_object)
        with tempfile.TemporaryDirectory(prefix='squad-bind-') as directory:
            executable=Path(directory)/'squad';executable.write_bytes(binary);executable.chmod(0o700)
            version=probe_version(executable)
        development_identity(version,pin['source_commit'],tag)
        if not version.endswith('; target '+target+')'):raise RuntimeError('embedded target differs from archive')
        pin['artifact']=dict(sha256=sha(binary),version=version,target=target)
        encoded=(json.dumps(pin,indent=2,sort_keys=True)+'\n').encode()
        with tarfile.open(output,'w:xz') as bound:
            for original in members:
                member=copy.copy(original)
                if member.name==pin_member.name:
                    member.size=len(encoded);bound.addfile(member,io.BytesIO(encoded))
                else:
                    bound.addfile(member,archive.extractfile(original) if original.isfile() else None)
    return sha(old_archive), sha(output.read_bytes())

def validate_manifest(value, archives):
    """Validate cargo-dist's artifact map before changing any compiled archive.

    cargo-dist 0.34 records the archive digest at
    artifacts[filename].checksums.sha256; checksum files are separate artifacts.
    Do not treat a digest elsewhere in the document as artifact authority.
    """
    artifacts = value.get('artifacts') if isinstance(value, dict) else None
    if not isinstance(artifacts, dict):
        raise RuntimeError('dist manifest is missing its artifacts map')
    for path in archives:
        target = next(t for t in TARGETS if path.name == 'squad-cli-' + t + '.tar.xz')
        entry = artifacts.get(path.name)
        sidecar = path.with_name(path.name + '.sha256')
        checksum = artifacts.get(sidecar.name)
        for record, file, kind in ((entry, path, 'executable-zip'), (checksum, sidecar, 'checksum')):
            if (not isinstance(record, dict) or record.get('name') != file.name
                    or record.get('kind') != kind or record.get('target_triples') != [target]
                    or not isinstance(record.get('path'), str)
                    or Path(record['path']).resolve() != file.resolve()):
                raise RuntimeError('dist manifest artifact placement differs: ' + file.name)
        if entry.get('checksum') != sidecar.name:
            raise RuntimeError('dist manifest checksum link differs: ' + path.name)
        if not isinstance(entry.get('checksums'), dict) or entry['checksums'].get('sha256') != sha(path.read_bytes()):
            raise RuntimeError('dist manifest archive SHA-256 differs: ' + path.name)
        if not sidecar.is_file() or sidecar.read_text().split() != [sha(path.read_bytes()), path.name]:
            raise RuntimeError('archive checksum sidecar differs: ' + path.name)
        if 'checksums' in checksum and (not isinstance(checksum['checksums'], dict)
                or checksum['checksums'].get('sha256') != sha(sidecar.read_bytes())):
            raise RuntimeError('dist manifest sidecar SHA-256 differs: ' + sidecar.name)


def bind_archives(archives, tag, manifest=None, source_pin=None, probe_version=probe):
    value = None
    if manifest is not None:
        value = json.loads(manifest.read_text(), object_pairs_hook=unique_object)
        validate_manifest(value, archives)
    replacements = {}
    with ExitStack() as stack:
        staged = {}
        for archive in archives:
            directory = Path(stack.enter_context(tempfile.TemporaryDirectory(
                dir=archive.parent, prefix='.squad-bind-')))
            output = directory / archive.name
            old_digest, digest = stage_archive(archive, output, tag, probe_version, source_pin)
            replacements[old_digest] = digest
            staged[archive] = output
            sidecar = archive.with_name(archive.name + '.sha256')
            staged_sidecar = directory / sidecar.name
            sidecar_bytes = (digest + '  ' + archive.name + '\n').encode()
            staged_sidecar.write_bytes(sidecar_bytes)
            staged[sidecar] = staged_sidecar
            sidecar_digest = sha(sidecar_bytes)
            if sidecar.exists():
                replacements[sha(sidecar.read_bytes())] = sidecar_digest
            if value is not None:
                value['artifacts'][archive.name]['checksums']['sha256'] = digest
                checksum = value['artifacts'][sidecar.name]
                if 'checksums' in checksum:
                    checksum['checksums']['sha256'] = sidecar_digest
        if value is not None:
            directory = Path(stack.enter_context(tempfile.TemporaryDirectory(
                dir=manifest.parent, prefix='.squad-bind-')))
            staged_manifest = directory / manifest.name
            staged_manifest.write_text(json.dumps(value, indent=2) + '\n')
            staged[manifest] = staged_manifest
        install_staged(staged)
    return replacements


def install_staged(staged):
    # Every validation and write is complete before replacing an input. Keep
    # same-filesystem backups so a failed replacement can also be retried.
    backups = {}
    for original, output in staged.items():
        if original.exists():
            output.chmod(stat.S_IMODE(original.stat().st_mode))
            backup = output.parent / ('.original-' + output.name)
            os.link(original, backup)
            backups[original] = backup
    replaced = []
    try:
        for original, output in staged.items():
            os.replace(output, original)
            replaced.append(original)
    except OSError:
        for original in reversed(replaced):
            if original in backups:
                os.replace(backups[original], original)
            else:
                original.unlink()
        raise

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--artifacts-dir',type=Path,default=Path('target/distrib'))
    parser.add_argument('--tag',required=True)
    targets=parser.add_mutually_exclusive_group(required=True)
    targets.add_argument('--target',action='append',choices=TARGETS)
    targets.add_argument('--targets-json')
    parser.add_argument('--dist-manifest',type=Path)
    parser.add_argument('--source-pin',type=Path,help='explicit source/controller pin for tagless rehearsal archives built before pin integration')
    args=parser.parse_args()
    selected=args.target if args.target is not None else json.loads(args.targets_json)
    if not isinstance(selected,list) or not selected or any(t not in TARGETS for t in selected) or len(selected)!=len(set(selected)):
        parser.exit(1,'Exactly the supported compiled targets must be selected\n')
    archives=[args.artifacts_dir/('squad-cli-'+target+'.tar.xz') for target in selected]
    if any(not path.is_file() for path in archives):parser.exit(1,'Compiled target archive is missing\n')
    if not archives:parser.exit(1,'No compiled release archives to bind\n')
    bind_archives(archives, args.tag, args.dist_manifest, args.source_pin)
    for archive in archives:
        print('Bound ' + archive.name)
