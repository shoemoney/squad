#!/usr/bin/env python3
"""Bind the final compiled executable to its source inventory, then rechecksum."""
import argparse
import copy
import hashlib
import io
import json
import os
from pathlib import Path
import re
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
    target=next((t for t in TARGETS if path.name=='squad-cli-'+t+'.tar.xz'),None)
    if target is None:raise RuntimeError('unsupported archive '+path.name)
    prefix='squad-cli-'+target+'/'
    old_archive=path.read_bytes()
    sidecar=path.with_name(path.name+'.sha256')
    old_sidecar=sidecar.read_bytes() if sidecar.exists() else None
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
        with tempfile.NamedTemporaryFile(dir=path.parent,prefix='.'+path.name,delete=False) as temporary:
            temporary_path=Path(temporary.name)
        try:
            with tarfile.open(temporary_path,'w:xz') as bound:
                for original in members:
                    member=copy.copy(original)
                    if member.name==pin_member.name:
                        member.size=len(encoded);bound.addfile(member,io.BytesIO(encoded))
                    else:
                        bound.addfile(member,archive.extractfile(original) if original.isfile() else None)
            os.replace(temporary_path,path)
        finally:
            temporary_path.unlink(missing_ok=True)
    sidecar.write_text(sha(path.read_bytes())+'  '+path.name+'\n')
    replacements={sha(old_archive):sha(path.read_bytes())}
    if old_sidecar is not None:replacements[sha(old_sidecar)]=sha(sidecar.read_bytes())
    return replacements

def replace_hashes(value,replacements):
    if isinstance(value,dict):return {k:replace_hashes(v,replacements) for k,v in value.items()}
    if isinstance(value,list):return [replace_hashes(v,replacements) for v in value]
    return replacements.get(value,value) if isinstance(value,str) else value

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
    replacements={}
    for archive in archives:
        replacements.update(bind_archive(archive,args.tag,source_pin=args.source_pin));print('Bound '+archive.name)
    # cargo-dist may carry archive/sidecar SHA-256 values in its local metadata.
    if args.dist_manifest:
        value=json.loads(args.dist_manifest.read_text(),object_pairs_hook=unique_object)
        args.dist_manifest.write_text(json.dumps(replace_hashes(value,replacements),indent=2)+'\n')
