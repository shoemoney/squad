#!/usr/bin/env python3
"""Shipping-only Unix environment contracts; no provider/key/config files."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

VARIABLES=('APPDATA','LOCALAPPDATA')

def observe(binary, variable, root, invoke=subprocess.run):
    env=dict(HOME=str(root),PATH='/usr/bin:/bin:/usr/sbin:/sbin',SQUAD_CATALOG='off',SQUAD_PING='off',NO_COLOR='1',HTTP_PROXY='http://127.0.0.1:9',HTTPS_PROXY='http://127.0.0.1:9',ALL_PROXY='http://127.0.0.1:9',NO_PROXY='127.0.0.1,localhost')
    command=[str(binary),'--env-file','/dev/null','--data-dir',str(root/'data'),'doctor','--setup-status']
    env[variable]=str(root/'windows-only')
    valid=invoke(command,env=env,cwd=root,capture_output=True,timeout=30)
    invalid={os.fsencode(k):os.fsencode(v) for k,v in env.items()}
    invalid[variable.encode()]=b'never-echo-invalid-value-\xff'
    rejected=invoke(command,env=invalid,cwd=root,capture_output=True,timeout=30)
    text=(rejected.stdout+rejected.stderr).decode(errors='replace')
    normal=(valid.stdout+valid.stderr).decode(errors='replace')
    diagnostic=variable+' must contain valid UTF-8'
    def statuses(output):
        return [line for line in output.splitlines() if line.startswith('SQUAD_DOCTOR_STATUS=')]

    if valid.returncode != 1 or statuses(normal) != ['SQUAD_DOCTOR_STATUS=missing_api_key']:
        raise RuntimeError('valid-value control did not reach doctor with only the expected missing key')
    if diagnostic in normal:
        raise RuntimeError('valid Windows-path value caused encoding error')
    if rejected.returncode != 1 or statuses(text) != ['SQUAD_DOCTOR_STATUS=failed'] or diagnostic not in text:
        raise RuntimeError('shared non-UTF8 environment guard did not produce the expected doctor refusal')
    if 'never-echo-invalid-value' in text:
        raise RuntimeError('invalid environment value leaked')
    return dict(status='PASS',detail='Valid value reaches doctor with only the expected missing key; non-UTF8 value receives the typed doctor refusal with exit 1',valid_exit=valid.returncode,invalid_exit=rejected.returncode,valid_output=normal,output=text)

def run(binary,output):
    pinned=hashlib.sha256(binary.read_bytes()).hexdigest()
    features={}
    with tempfile.TemporaryDirectory(prefix='squad-platform-contract-') as directory:
        for variable in VARIABLES:
            root=Path(directory)/variable;root.mkdir()
            try:features['env.'+variable]=observe(binary,variable,root)
            except Exception as error:features['env.'+variable]=dict(status='FAIL',detail=str(error))
    if hashlib.sha256(binary.read_bytes()).hexdigest()!=pinned:raise RuntimeError('binary changed')
    output.write_text(json.dumps(dict(binary=str(binary),binarySha256=pinned,features=features),indent=2)+'\n')
    return int(any(row['status']!='PASS' for row in features.values()))

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('binary',type=lambda p:Path(p).resolve(strict=True));parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args();raise SystemExit(run(args.binary,args.output))
