"""Freeze explicitly selected executables and verify their identities before use."""
import asyncio
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


async def output(path,*args):
    with tempfile.TemporaryDirectory(prefix='squad-identity-') as home:
        process=await asyncio.create_subprocess_exec(str(path),*args,cwd=home,
            env={'HOME':home,'PATH':'/usr/bin:/bin'},stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.PIPE)
        try:
            out,err=await asyncio.wait_for(process.communicate(),20)
            if process.returncode:raise AssertionError('artifact identity probe failed: '+str(path))
            return out.decode()
        finally:
            if process.returncode is None:process.kill();await process.wait()


async def identity(path,role):
    if role=='binary':
        text=await output(path,'--version')
        version=re.search(r'^squad ([0-9]+\.[0-9]+\.[0-9]+[^\s]*)',text)
        if not version:raise AssertionError('binary did not identify as squad')
        commit=re.search(r'commit ([a-f0-9]{40})',text)
        if commit:return {'role':role,'version':version[1],'sourceCommit':commit[1],'sourceEvidence':'embedded build metadata'}
        # Published older artifacts predate embedded source metadata. Bind the
        # recorded version to its local release tag; never invent an embedded SHA.
        commit=subprocess.check_output(['git','rev-parse','v'+version[1]+'^{commit}'],
            cwd=Path(__file__).resolve().parents[2],text=True).strip()
        return {'role':role,'version':version[1],'sourceCommit':commit,'sourceEvidence':'release tag; artifact has no embedded commit'}
    text=await output(path,*(['--e2e-identity'] if role=='fixture' else ['--exact','e2e_artifact_identity','--nocapture']))
    if role=='companion':
        match=re.search(r'SQUAD_E2E_IDENTITY:(\{[^\n]*\})',text,re.M)
        if not match:raise AssertionError('companion identity missing (not a Squad test artifact)')
        text=match[1]
    value=json.loads(text)
    if value.get('role')!=role or not re.fullmatch(r'[a-f0-9]{40}',value.get('sourceCommit','')) or not value.get('version'):
        raise AssertionError('invalid artifact role/version/source commit')
    return value


class Pinned:
    def __init__(self,path,record):
        self.path,self.record=Path(path),record
        self.observed={k:record[k] for k in ("role","version","sourceCommit")}
    def verify(self):
        actual={**self.observed,'sha256':digest(self.path)}
        for key in ('sha256','role','version','sourceCommit'):
            if actual[key]!=self.record[key]:raise AssertionError('artifact identity mismatch: '+key)


async def freeze(source,destination,role):
    source=Path(source).resolve();before=digest(source)
    expected=os.environ.get('SQUAD_E2E_EXPECT_BINARY_SHA256') if role=='binary' else None
    if expected and before!=expected:raise AssertionError('binary SHA-256 pin mismatch before use')
    shutil.copy2(source,destination)
    if digest(source)!=before or digest(destination)!=before:raise AssertionError('artifact changed while snapshotting')
    record=await identity(destination,role)
    if digest(destination)!=before:raise AssertionError('artifact changed during identity probe')
    record.update({'path':str(source),'snapshot':str(destination),'sha256':before})
    pinned=Pinned(destination,record);pinned.verify()
    return pinned


async def companion_tests(path):
    text=await output(path,'--list','--format','terse')
    names=set(re.findall(r'^(.+): test$',text,re.M))
    if 'e2e_artifact_identity' not in names or len(names)<30:
        raise AssertionError('companion has no complete MCP regression matrix')
    return names


def verify_companion_result(text,names):
    passed=set(re.findall(r'^test (.+) \.\.\. ok$',text,re.M))
    match=re.search(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored;',text)
    if passed!=names or not match or int(match[1])!=len(names):
        raise AssertionError('companion did not execute every pinned test (zero exit is insufficient)')


def source_fingerprint(root):
    root=Path(root)
    files=sorted(set(root.glob("crates/**/*.rs")) | set(root.glob("**/Cargo.toml")) | {root/"Cargo.lock"})
    value=hashlib.sha256()
    for path in files:
        if 'target' in path.relative_to(root).parts:continue
        if path.is_symlink():raise AssertionError('source fingerprint refuses symlinks')
        value.update(str(path.relative_to(root)).encode()+b'\0'+path.read_bytes()+b'\0')
    return value.hexdigest()
