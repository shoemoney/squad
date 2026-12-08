"""Seeded falsification checks: injected faults must make a real suite run fail."""
import asyncio
import copy
import json
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import sys
import tempfile

SEED=0x5A17


async def seeded_fault(m,kind):
    rng=random.Random(SEED)
    if kind=='source-control':return
    if kind=='sha256':
        path=m.PINS['binary'].path
        with path.open('r+b') as stream:
            stream.seek(rng.randrange(path.stat().st_size));byte=stream.read(1);stream.seek(-1,1);stream.write(bytes([byte[0]^1]))
        m.PINS['binary'].verify()
    elif kind in ('version','sourceCommit'):
        pin=copy.copy(m.PINS['binary']);pin.record=dict(pin.record)
        pin.record[kind]=('0'*64 if kind=='sha256' else 'seeded-wrong-'+str(rng.randrange(10000)))
        pin.verify()
    elif kind=='empty-companion':
        m.artifact_identity.verify_companion_result('',m.COMPANION_TEST_NAMES)
    elif kind=='async-leak':
        asyncio.create_task(asyncio.sleep(60+rng.randrange(10)))
    elif kind=='async-entry':
        class FailedEntry:
            async def __aenter__(self):
                self.pending='seeded incomplete terminal escape'
                self.process=await asyncio.create_subprocess_exec(sys.executable,'-c','import time; time.sleep(60)',stdout=asyncio.subprocess.DEVNULL,stderr=asyncio.subprocess.DEVNULL)
                raise AssertionError('seeded async entry failure')
            async def __aexit__(self,*args):pass
        m.case_resources.manage(FailedEntry,m)
        entry=FailedEntry()
        try:await entry.__aenter__()
        except AssertionError:
            m.check(entry.process.returncode is not None and not entry.pending and id(entry) not in m.case_resources.LEASES,'failed entry was not cleaned')
            m.NEGATIVE_CHECKS.append({'item':kind,'seed':SEED,'processStopped':True,'entriesRemaining':0})
            raise
    elif kind=='http-failure':
        async def operation(transport):
            with tempfile.TemporaryDirectory(prefix='squad-transport-fault-') as home:
                async with m.Provider() as provider:
                    options={} if transport=='stdio' else {'server_args':('--public-url','http://squad.example/mcp'),'public_host':'wrong.example'}
                    async with m.Server(home,provider,transport,**options) as server:
                        await server.tool('squad_roster',{})
        await m.prove_transports('_seeded_fault',operation)
    elif kind=='delete-consent':m.assert_delete_refusal(0,'seeded success','')
    elif kind=='presence':
        m.validate_output({'participants':[{'nick':'member0','status':'offline','queueDepth':0,'observedAt':'2026-01-01T00:00:00Z','errorCode':'MODEL_UNAVAILABLE'}]},Path('.'))
    elif kind=='clock':
        from dev_proofs import assert_expiry
        assert_expiry(m,{'status':'working'})
    elif kind=='race':
        from dev_proofs import assert_race_entry
        assert_race_entry(m,False)
    else:raise AssertionError('unknown seeded fault')


async def negative_checks(m):
    # Each negative is a separate invocation of the actual suite, not a mocked
    # assertion return value. Its JSON must contain FAIL and its exit must fail.
    with tempfile.TemporaryDirectory(prefix='squad-negative-checks-') as temporary:
        home=Path(temporary)
        receipt={'sourceCommit':m.PINS['companion'].record['sourceCommit'],
                 'sourceFingerprint':m.artifact_identity.source_fingerprint(m.ROOT),
                 'artifacts':{role:{'sha256':m.PINS[role].record['sha256']} for role in ('fixture','companion')}}
        manifest=home/'helpers.json';manifest.write_text(json.dumps(receipt))
        kinds=('sha256','version','sourceCommit','empty-companion','async-leak','async-entry','http-failure','delete-consent','presence','clock','race','true-companion','source-migration','source-prompt')
        for kind in kinds:
            report=home/(kind+'.json')
            env={'HOME':str(home),'PATH':'/usr/bin:/bin','SQUAD_E2E_FIXTURE':str(m.FIXTURE),
                 'SQUAD_E2E_MCP_TESTS':str(m.COMPANION),'SQUAD_E2E_TOOLS_MANIFEST':str(manifest),
                 'SQUAD_E2E_RESULT':str(report),'SQUAD_E2E_NEGATIVE':kind}
            if kind=='true-companion':env['SQUAD_E2E_MCP_TESTS']=shutil.which('true') or '/bin/true'
            if kind in ('version','sourceCommit'):
                setting={'sha256':'SHA256','version':'VERSION','sourceCommit':'SOURCE_COMMIT'}[kind]
                env['SQUAD_E2E_EXPECT_BINARY_'+setting]='0'*64 if kind=='sha256' else 'seeded-wrong' 
            command=[sys.executable,str(m.ROOT/'scripts/e2e/mcp_data.py'),str(m.BINARY)]
            if kind.startswith('source-'):
                shadow=home/kind;shadow.mkdir()
                # Hard links keep the complete tracked-tree fixture cheap. The
                # changed file is replaced, never edited through a shared inode.
                paths=m.artifact_identity.source_paths(m.ROOT)
                for name in paths:
                    destination=shadow/name;destination.parent.mkdir(parents=True,exist_ok=True)
                    try:os.link(m.ROOT/name,destination)
                    except OSError:shutil.copy2(m.ROOT/name,destination)
                env['GIT_DIR']=subprocess.check_output(['git','rev-parse','--absolute-git-dir'],cwd=m.ROOT,text=True).strip()
                env['GIT_WORK_TREE']=str(shadow)
                # Call the real suite bootstrap with a different source root,
                # not a mocked digest. Normal runner users cannot override ROOT.
                program=('import asyncio,sys\nfrom pathlib import Path\nsys.path.insert(0,'+repr(str(m.ROOT/'scripts/e2e'))+')\n'
                         'import mcp_data as m\nm.ROOT=Path('+repr(str(shadow))+')\n'
                         'try:\n result=asyncio.run(m.main())\nfinally:\n if m.SNAPSHOT is not None:m.SNAPSHOT.cleanup()\nsys.exit(result)\n')
                command=[sys.executable,'-c',program,str(m.BINARY)]
                control_report=home/(kind+'-control.json')
                control=await asyncio.create_subprocess_exec(*command,cwd=m.ROOT,
                    env={**env,'SQUAD_E2E_NEGATIVE':'source-control','SQUAD_E2E_RESULT':str(control_report)},
                    stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.STDOUT)
                try:control_out,_=await asyncio.wait_for(control.communicate(),60)
                finally:
                    if control.returncode is None:control.kill();await control.wait()
                m.check(control.returncode==0 and control_report.exists(),'unmutated source control failed: '+control_out.decode()[-1500:])
                control_value=json.loads(control_report.read_text())
                m.check(control_value['features']['data-e2e-prerequisites']['status']=='PASS','unmutated manifest was not accepted')
                name=included_fixture(m,paths,kind)
                destination=shadow/name;before=destination.read_bytes();data=bytearray(before);offset=rng_offset(SEED,len(data));data[offset]^=1
                replacement=destination.with_name(destination.name+'.mutated');replacement.write_bytes(data);replacement.chmod(destination.stat().st_mode);replacement.replace(destination)
                m.check((m.ROOT/name).read_bytes()==before,'mutation changed workspace source')
            process=await asyncio.create_subprocess_exec(*command,cwd=m.ROOT,env=env,stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.STDOUT)
            try:out,_=await asyncio.wait_for(process.communicate(),60)
            finally:
                if process.returncode is None:process.kill();await process.wait()
            m.check(process.returncode==1 and report.exists(),'seeded '+kind+' did not produce a failing suite JSON: '+out.decode()[-1000:])
            value=json.loads(report.read_text());failures=[r for r in value['features'].values() if r['status']=='FAIL']
            m.check(failures,'seeded '+kind+' falsely passed')
            expected={
                'sha256':'sha256','version':'version pin mismatch','sourceCommit':'sourceCommit pin mismatch',
                'true-companion':'helper SHA-256 mismatch before use: companion',
                'empty-companion':'companion did not execute every pinned test',
                'async-leak':'case leaked','async-entry':'seeded async entry failure',
                'http-failure':'transport proof failed','delete-consent':'unconfirmed deletion was not explicitly refused',
                'presence':'unsupported probe-derived presence error','clock':'did not exercise SDK expiry',
                'race':'never reached post-validation barrier',
                'source-migration':'helper sources changed','source-prompt':'helper sources changed'}[kind]
            m.check(any(expected in failure.get('detail','') for failure in failures),
                    'seeded '+kind+' failed for the wrong reason: '+str(failures))
            if kind not in ('version','sourceCommit','true-companion','sha256','source-migration','source-prompt'):
                m.check(value['features']['data-e2e-prerequisites']['status']=='PASS',
                        'seeded fault was masked by a prerequisite failure')

            if kind=='async-entry':m.check(value['negativeChecks'][0]['processStopped'],'entry child survived failure')
            if kind=='http-failure':
                statuses=value['transports']['_seeded_fault']
                m.check(statuses['stdio']['status']=='PASS' and statuses['http']['status']=='FAIL','transport fault did not preserve distinct outcomes')
            record={'item':kind,'seed':SEED,'suiteExit':process.returncode,'observed':'FAIL','detail':failures[0]['detail']}
            if kind.startswith('source-'):record.update({'controlExit':control.returncode,'controlPrerequisites':'PASS','mutatedPath':name,'changedBytes':1,'sourceUnchanged':True})
            m.NEGATIVE_CHECKS.append(record)
    await isolate_entries(m)


def rng_offset(seed,length):return random.Random(seed).randrange(length)


def included_fixture(m,paths,kind):
    for name in paths:
        if not name.endswith('.rs'):continue
        source=m.ROOT/name
        for literal in re.findall(r'include_(?:str|bytes)!\s*\(\s*"([^"\n]+)"',source.read_text()):
            target=(source.parent/literal).resolve()
            try:relative=target.relative_to(m.ROOT).as_posix()
            except ValueError:continue
            matches=(relative.startswith('crates/squad-store/migrations/') and relative.endswith('.sql')) if kind=='source-migration' else ('/prompts/' in relative and relative.endswith('.md'))
            if matches and relative in paths:return relative
    raise AssertionError('no actual compile-time include found for '+kind)


async def isolate_entries(m):
    for transport in ('stdio','http'):
        with tempfile.TemporaryDirectory(prefix='squad-entry-isolation-') as directory:
            root=Path(directory);a=root/'a';b=root/'b';a.mkdir();b.mkdir()
            token=m.ACTIVE_FEATURE.set('isolation-a-'+transport)
            try:
                async with m.Provider() as provider, m.Server(a,provider,transport,task_capable=True) as old:
                    args=m.direct_args(m.DIRECT[0]);args['members']=['member0']
                    task=await old.call('tools/call',m.task_call(args))
                    # Plant an unconsumed pending entry; exit must clear it.
                    old.pending[SEED]=asyncio.get_running_loop().create_future()
            finally:m.ACTIVE_FEATURE.reset(token)
            m.check(not old.pending,'prior case left pending entries')
            token=m.ACTIVE_FEATURE.set('isolation-b-'+transport)
            try:
                try:await old.rpc('tasks/get',{'taskId':task['taskId']})
                except AssertionError as error:m.check('another case' in str(error),'wrong cross-case refusal')
                else:raise AssertionError('prior case entry was accessible')
                async with m.Provider() as provider, m.Server(b,provider,transport,task_capable=True) as fresh:
                    response=await fresh.rpc('tasks/get',{'taskId':task['taskId']})
                    m.check('Unknown or expired task' in str(response.get('error')),'new process saw prior task entries')
            finally:m.ACTIVE_FEATURE.reset(token)
            m.NEGATIVE_CHECKS.append({'item':'entry-isolation','transport':transport,'seed':SEED,'pendingAfterExit':0,'priorTaskVisible':False})
