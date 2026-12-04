#!/usr/bin/env python3
"""Temporarily ignore CLI inputs and require consumer-level assertions to catch them.

Mutations are never committed. Exact source backups are retained under the owned
Cargo target during the campaign, and restored in finally before a healthy build.
Run only when no other process is building in that target or editing these files.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
FILES = {name: ROOT / 'crates/squad-cli/src' / (name + '.rs')
         for name in ('main', 'send', 'catalog')}

def mutations():
    result = []
    def add(name, case, file, old, new):
        result.append((name, case, file, old, new))
    add('D4-quota-status', 'quota_output', 'send', 'return Ok(7);', 'return Ok(5);')
    add('D5-quote', 'send_resume_export', 'send', 'meta.quote.push(record.event_id);', 'let _ = record.event_id;')
    add('D5-verbose', 'send_resume_export', 'send', 'args.verbose', 'false')
    add('D5-tournament-tokens', 'mode_tournament', 'send',
        'input.tournament_entry_tokens = args.tournament_entry_tokens;',
        'input.tournament_entry_tokens = None;')
    for name, field in [('skip-ping','skip_ping'), ('force-ping','force_ping'), ('no-catalog-update','no_catalog_update')]:
        add('D6-'+name, 'network_policy', 'main', 'cli.'+field, 'false')
    add('D6-refresh', 'network_policy', 'main', 'catalog_options.refresh = *refresh;', 'catalog_options.refresh = false;')
    marker = '    let mut options = squad_protocol::config::LoadOptions::from_environment(cwd, &environment);'
    envs = [
        ('PING','network_policy','off'), ('CATALOG','network_policy','off'),
        ('USER_NAME','environment_effects',None), ('PERSONA_MEMBER0','environment_effects',None),
        ('REASONING_EFFORT','environment_effects',None), ('REASONING_EFFORT_MEMBER0','environment_effects',None),
        ('JUDGE_MODEL','environment_effects','fixture/judge'), ('JUDGE_REASONING_EFFORT','environment_effects',None),
        ('ROOM_WORDS','environment_effects',None), ('TURN_WORDS','environment_effects',None),
        ('FINAL_TURN_WORDS','environment_effects',None), ('PLAN_WORDS','environment_effects',None),
        ('JUDGE_FALLBACKS','judge_fallback','member2,member3'),
        ('ALIAS_CACHE_TTL_SECONDS','environment_cache',None), ('LOG_LEVEL','environment_log',None),
        ('PING_CACHE_TTL_SECONDS','network_policy',None), ('PING_TIMEOUT_SECONDS','network_policy',None)]
    for name, case, replacement in envs:
        statement = ('environment.remove("SQUAD_'+name+'");' if replacement is None else
                     'environment.insert("SQUAD_'+name+'".into(), "'+replacement+'".into());')
        add('D7-'+name.lower(), case, 'main', marker, '    '+statement+'\n'+marker)
    add('D8-cheap', 'catalog_proof', 'catalog', 'if free || cheap {', 'if free {')
    add('D8-explicit-selectors', 'catalog_proof', 'catalog', 'for id in ids {',
        'for id in &(if ids.is_empty() { Vec::new() } else { vec!["fixture/member0".to_owned()] }) {')
    add('D8-skip-paid', 'catalog_proof', 'catalog', '    for model in models {', '    remaining = 0.0;\n    for model in models {')
    add('D8-ignore-budget', 'catalog_proof', 'catalog', '    for model in models {', '    remaining = 1.0;\n    for model in models {')
    return result


def wait_for_ci():
    while True:
        check = subprocess.run(['pgrep','-fl','actions-runner.*Runner.Worker|cargo-nextest|nextest'], capture_output=True,text=True)
        jobs = [line for line in check.stdout.splitlines()
                if 'actions-runner-squad' in line or 'Runner.Worker' in line or 'cargo-nextest' in line or 'nextest' in line]
        if not jobs:
            return
        print('CI has priority; waiting: '+repr(jobs), flush=True)
        time.sleep(30)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--fixture',required=True)
    parser.add_argument('--output',required=True)
    parser.add_argument('--only',action='append')
    args = parser.parse_args()
    target = Path.home()/'squad-build/cli-contract'
    env = {key: os.environ[key] for key in ('PATH','HOME','CARGO_HOME','RUSTUP_HOME','TMPDIR','LANG','SDKROOT','DEVELOPER_DIR') if key in os.environ}
    env.update(CARGO_TARGET_DIR=str(target),CARGO_BUILD_JOBS='4')
    output = Path(args.output).resolve()
    output.mkdir(parents=True,exist_ok=True)
    originals = {name: path.read_bytes() for name,path in FILES.items()}
    for name,path in FILES.items():
        committed = subprocess.check_output(['git','show','HEAD:'+str(path.relative_to(ROOT))],cwd=ROOT)
        if committed != originals[name]:
            raise RuntimeError('Production source must start committed: '+str(path))
    journal = target/'semantic-source-backups'
    journal.mkdir(exist_ok=True)
    for name,body in originals.items():
        (journal/(name+'.rs')).write_bytes(body)
    def restore():
        for name,body in originals.items():
            FILES[name].write_bytes(body)
    def build(log):
        wait_for_ci()
        with log.open('w') as stream:
            subprocess.run(['nice','-n','15','cargo','build','-p','squad-cli','--bin','squad','--offline','--locked'],cwd=ROOT,env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)
    evidence = dict(head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
                    sourceSha256={name:hashlib.sha256(body).hexdigest() for name,body in originals.items()},mutations=[])
    failed = False
    try:
        for name,case,file,old,new in mutations():
            if args.only and name not in args.only:
                continue
            restore()
            source = originals[file].decode()
            assert old in source, (name,old)
            mutated = source.replace(old,new)
            FILES[file].write_text(mutated)
            item = dict(id=name,case=case,file=str(FILES[file].relative_to(ROOT)),old=old,new=new,
                        mutantSha256=hashlib.sha256(mutated.encode()).hexdigest())
            evidence['mutations'].append(item)
            print('Building '+name,flush=True)
            build(output/(name+'-build.log'))
            report = output/(name+'.json')
            with (output/(name+'-suite.log')).open('w') as stream:
                run = subprocess.run([sys.executable,str(ROOT/'scripts/e2e/suite.py'),str(target/'debug/squad'),
                    '--fixture',str(Path(args.fixture).resolve()),'--case',case,'--output',str(report)],cwd=ROOT,env=env,stdout=stream,stderr=subprocess.STDOUT)
            data = json.loads(report.read_text())
            tests = data.get('tests',data.get('cases',[]))
            if isinstance(tests,dict):
                tests = [dict(value,name=key) for key,value in tests.items()]
            selected = [test for test in tests if test.get('name',test.get('id'))==case]
            item.update(returncode=run.returncode,selected=[{k:v for k,v in test.items() if k not in ('commands','observations')} for test in selected],report=report.name,
                        runValid=data.get('runValid'),identityError=data.get('identityError'))
            item['killed'] = run.returncode==1 and len(selected)==1 and selected[0].get('status')=='FAIL' and data.get('runValid',True) and not data.get('identityError')
            if not item['killed']:
                failed = True
            print(name+': '+('KILLED' if item['killed'] else 'INVALID OR SURVIVED'),flush=True)
            (output/'summary.json').write_text(json.dumps(evidence,indent=2)+'\n')
            if failed:
                break
    finally:
        restore()
        evidence['sourceRestored'] = all(path.read_bytes()==originals[name] for name,path in FILES.items())
        print('Restored production source; rebuilding healthy candidate',flush=True)
        build(output/'restored-build.log')
        (output/'summary.json').write_text(json.dumps(evidence,indent=2)+'\n')
        for backup in journal.iterdir():
            backup.unlink()
        journal.rmdir()
    return 1 if failed else 0

if __name__=='__main__':
    raise SystemExit(main())
