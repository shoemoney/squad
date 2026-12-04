"""Real-process session management and adversarial deletion contracts."""
import asyncio
import hashlib
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import uuid

DEFECT='E2E-DATA-005'


def invariant(m,condition,message):m.check(condition,DEFECT+': '+message)


def rows(path,tables=('events','attempts','spend_daily','session_meta','session_lifecycle')):
    with sqlite3.connect('file:'+str(path)+'?mode=ro',uri=True) as db:
        available={r[0] for r in db.execute("SELECT name FROM sqlite_schema WHERE type='table'")}
        return {table:sorted(map(repr,db.execute('SELECT * FROM "'+table+'"').fetchall()))
                for table in tables if table in available}


async def create(m,home,provider,prompt='DELETE_PROOF_KEEP_CONVERSATION'):
    code,text,error=await m.cli(home,provider,'sessions','--json')
    m.check(code==0,error)
    before={r['id'] for r in json.loads(text)['sessions']}
    code,text,error=await m.cli(home,provider,'send','@member0 '+prompt,'--yes','--json')
    m.check(code==0,'real session creation failed: '+error)
    code,text,error=await m.cli(home,provider,'sessions','--json')
    m.check(code==0,error)
    added={r['id'] for r in json.loads(text)['sessions']}-before
    m.check(len(added)==1,'send did not create exactly one real session')
    identifier=added.pop()
    directory=home/'room/sessions'/identifier
    m.check(rows(directory/'squad.db')['events'],'real session has no events')
    return identifier,directory


async def lifecycle_control(m,home,provider):
    """An unsupported command must never masquerade as an adversarial refusal."""
    identifier,directory=await create(m,home,provider,'LIFECYCLE_POSITIVE_CONTROL')
    code,out,err=await m.cli(home,provider,'sessions','rename',identifier,'Positive control','--json')
    m.check(code==0 and json.loads(out)['type']=='session.updated','lifecycle positive control rename failed: '+err)
    before=rows(directory/'squad.db')
    code,out,err=await m.cli(home,provider,'sessions','delete',identifier,'--yes','--json')
    m.check(code==0 and json.loads(out)['type']=='session.updated','lifecycle positive control delete failed: '+err)
    m.check((directory/'.deleted').is_file(),'lifecycle positive control did not create a deletion receipt')
    retired=home/'room/deleted-sessions'/identifier/'ledger.db'
    m.check(retired.is_file(),'lifecycle positive control did not retire the ledger')
    after=rows(retired)
    m.check(not after['events'] and after['spend_daily']==before['spend_daily'],'lifecycle positive control lost spend or retained conversation')


async def exports(m,home,provider,identifier,directory):
    internal=directory/'owned-export.md';external=home/('external-'+identifier+'.md')
    for path in (internal,external):
        code,text,error=await m.cli(home,provider,'-r',identifier,'export','room','-o',str(path))
        m.check(code==0,'real export failed: '+error)
        m.check('DELETE_PROOF_KEEP_CONVERSATION' in path.read_text(),'real export lost the session message')
    return internal,external,{p:p.read_bytes() for p in (internal,external)}


async def prompt(m,home,provider,identifier,answer,extra=()):
    async with m.TerminalProcess(home,provider.env(home,NO_COLOR='1'),
            '--env-file','/dev/null','--data-dir','room','sessions','delete',identifier,*extra) as terminal:
        await terminal.wait('Type delete to confirm')
        m.check(identifier in terminal.text(),'confirmation omitted the selected UUID')
        terminal.send(answer)
        await asyncio.wait_for(terminal.process.wait(),30)
        terminal.consume()
        m.check(terminal.process.returncode==0,'interactive confirmation failed')
        return bytes(terminal.raw)


async def confirmation_case(m):
    with tempfile.TemporaryDirectory(prefix='squad-delete-confirmation-') as temporary:
        home=Path(temporary)
        async with m.Provider() as provider:
            identifier,directory=await create(m,home,provider)
            before=rows(directory/'squad.db');traffic=len(await provider.traffic())
            for extra in ((),('--json',)):
                code,out,err=await m.cli(home,provider,'sessions','delete',identifier,*extra)
                m.assert_delete_refusal(code,out,err)
                m.check(rows(directory/'squad.db')==before,'unconfirmed script changed session data')
            async with m.TerminalProcess(home,provider.env(home,NO_COLOR='1'),
                    '--env-file','/dev/null','--data-dir','room','sessions','delete',identifier,'--json') as terminal:
                await asyncio.wait_for(terminal.process.wait(),10);terminal.consume()
                m.check(terminal.process.returncode==2 and b'--yes' in terminal.raw,'JSON deletion prompted or accepted without --yes')
                m.check(b'Type delete to confirm' not in terminal.raw,'JSON command prompted on a terminal')
            await prompt(m,home,provider,identifier,b'\r')
            m.check(rows(directory/'squad.db')==before,'default Enter confirmation deleted or changed data')
            m.check(not (directory/'.deleted').exists(),'cancelled confirmation created a receipt')
            m.check(len(await provider.traffic())==traffic,'confirmation spent provider money')


async def file_policy_case(m):
    with tempfile.TemporaryDirectory(prefix='squad-delete-files-') as temporary:
        home=Path(temporary)
        async with m.Provider() as provider:
            for with_files in (False,True):
                identifier,directory=await create(m,home,provider)
                internal,external,saved=await exports(m,home,provider,identifier,directory)
                before=rows(directory/'squad.db');traffic=len(await provider.traffic())
                if with_files:
                    code,out,err=await m.cli(home,provider,'sessions','delete',identifier,'--yes','--with-files','--json')
                    m.check(code==0,'--yes --with-files failed: '+err)
                    m.check(json.loads(out)['type']=='session.updated','deletion JSON outcome missing')
                    m.check(not directory.exists(),'--with-files retained the session directory')
                else:
                    await prompt(m,home,provider,identifier,b'delete\r')
                    m.check(directory.is_dir() and internal.read_bytes()==saved[internal],'default deletion lost session-owned exports')
                m.check(external.read_bytes()==saved[external],'deletion removed or changed an external export')
                ledger=home/'room/deleted-sessions'/identifier/'ledger.db'
                after=rows(ledger)
                m.check(after['spend_daily']==before['spend_daily'],'deletion refunded or lost daily spend')
                m.check(not after['events'] and not after['session_meta'],'retired ledger retained conversation/identity')
                for arguments in (('-r',identifier,'export','room'),('-r',identifier,'mcp'),('-r',identifier,'send','@member0 Never recreate','--json')):
                    code,out,err=await m.cli(home,provider,*arguments)
                    m.check(code==4,'deleted session was selectable: '+str(arguments))
                m.check(not (directory/'squad.db').exists(),'deleted selection recreated its database')
                m.check(len(await provider.traffic())==traffic,'delete or stale selection spent provider money')
            code,out,err=await m.cli(home,provider,'sessions','--json')
            m.check(code==0 and not json.loads(out)['sessions'],'deleted sessions remained discoverable')


async def rename_history_case(m):
    with tempfile.TemporaryDirectory(prefix='squad-rename-history-') as temporary:
        home=Path(temporary)
        async with m.Provider() as provider:
            identifier,directory=await create(m,home,provider)
            before=rows(directory/'squad.db',('events','attempts','spend_daily','session_meta'))
            code,out,err=await m.cli(home,provider,'sessions','rename',identifier[:8],'Named λ session','--json')
            m.check(code==0 and json.loads(out)['type']=='session.updated','rename failed: '+err)
            m.check(rows(directory/'squad.db',tuple(before))==before,'rename changed immutable events, identity, attempts or spend')


async def writer_metadata_case(m):
    with tempfile.TemporaryDirectory(prefix='squad-lifecycle-writer-') as temporary:
        home=Path(temporary)
        async with m.Provider() as provider:
            await lifecycle_control(m,home,provider)
            identifier,directory=await create(m,home,provider)
            before=rows(directory/'squad.db')
            (home/'room/writer-version.json').write_text('{invalid writer metadata')
            for arguments in (('sessions','rename',identifier,'Must stay unchanged'),('sessions','delete',identifier,'--yes')):
                code,out,err=await m.cli(home,provider,*arguments)
                m.check(code!=0,'invalid writer metadata accepted a mutator')
                m.check(rows(directory/'squad.db')==before,'invalid writer metadata lost or changed data')


async def path_refusal_case(m,kind):
    kinds={'directory':('directory-link','directory-lookalike'),
           'database':('database-link','database-lookalike'),
           'hardlink':('database-hardlink',)}[kind]
    for attack in kinds:
        with tempfile.TemporaryDirectory(prefix='squad-delete-path-') as temporary:
            home=Path(temporary)
            async with m.Provider() as provider:
                await lifecycle_control(m,home,provider)
                identifier,directory=await create(m,home,provider)
                protected=directory/'squad.db'
                if attack=='directory-link':
                    real=home/'protected-session';directory.rename(real);directory.symlink_to(real,target_is_directory=True);protected=real/'squad.db'
                elif attack=='directory-lookalike':
                    fake=home/'room/sessions'/str(uuid.uuid4());shutil.copytree(directory,fake);identifier=fake.name;directory=fake;protected=fake/'squad.db'
                elif attack=='database-link':
                    real=home/'protected.db';protected.rename(real);protected.symlink_to(real);protected=real
                elif attack=='database-lookalike':
                    other_home=home/'other-home';other_home.mkdir()
                    other,other_dir=await create(m,other_home,provider,'OTHER_DATABASE_MUST_SURVIVE');shutil.copy2(other_dir/'squad.db',protected)
                else:os.link(protected,home/'protected-hardlink.db')
                before=rows(protected);digest=hashlib.sha256(protected.read_bytes()).hexdigest()
                code,out,err=await m.cli(home,provider,'sessions','delete',identifier,'--yes','--with-files')
                m.DELETE_SAFETY_EVIDENCE.append({'feature':m.ACTIVE_FEATURE.get(),'attack':attack,'exitCode':code,
                    'protectedDatabaseExists':protected.exists(),'beforeSha256':digest,
                    'afterSha256':hashlib.sha256(protected.read_bytes()).hexdigest() if protected.is_file() else None})
                invariant(m,protected.exists(),attack+' removed the protected database')
                invariant(m,rows(protected)==before and hashlib.sha256(protected.read_bytes()).hexdigest()==digest,attack+' touched protected data before refusal')
                invariant(m,code!=0,attack+' was accepted instead of refused')
                invariant(m,bool((out+err).strip()) and 'panicked' not in out+err,attack+' had no clear refusal')


async def clean_confirmation_case(m):
    with tempfile.TemporaryDirectory(prefix='squad-delete-clean-text-') as temporary:
        home=Path(temporary)
        async with m.Provider() as provider:
            identifier,directory=await create(m,home,provider)
            with sqlite3.connect(directory/'squad.db') as db:
                db.execute('UPDATE session_lifecycle SET name=? WHERE singleton=1',('Unsafe\x1b[2J\x1b]52;c;Zml4dHVyZQ==\x07 name',))
            before=rows(directory/'squad.db')
            raw=await prompt(m,home,provider,identifier,b'\r')
            m.DELETE_SAFETY_EVIDENCE.append({'feature':m.ACTIVE_FEATURE.get(),'terminalControlsPresent':b'\x1b' in raw or b'\x07' in raw})
            invariant(m,b'\x1b' not in raw and b'\x07' not in raw,'confirmation emitted untrusted terminal controls')
            invariant(m,rows(directory/'squad.db')==before,'cancelled cleaned confirmation changed data')


def receipt_observer(root, directory, platform=None):
    platform = sys.platform if platform is None else platform
    if platform == 'darwin':
        library=directory/'receipt.dylib'
        command=['clang','-dynamiclib','-Wall','-Werror',str(root/'scripts/e2e/delete_receipt_interpose.c'),'-o',str(library)]
        variable='DYLD_INSERT_LIBRARIES'
    elif platform == 'linux':
        library=directory/'receipt.so'
        command=['cc','-shared','-fPIC','-Wall','-Wextra','-Werror',str(root/'scripts/e2e/delete_receipt_preload_linux.c'),'-o',str(library),'-ldl']
        variable='LD_PRELOAD'
    else:
        raise RuntimeError('receipt observer supports native macOS and Linux only')
    return library, command, variable


async def receipt_exclusive_case(m):
    if sys.platform not in ('darwin','linux'):raise m.NeedsDevBuild('receipt process observer is unavailable on this platform')
    with tempfile.TemporaryDirectory(prefix='squad-delete-receipt-') as temporary:
        home=Path(temporary);gate=home/'gate';gate.mkdir()
        library,command,variable=receipt_observer(m.ROOT,home)
        subprocess.run(command,check=True,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
        async with m.Provider() as provider:
            await lifecycle_control(m,home,provider)
            identifier,directory=await create(m,home,provider);before=rows(directory/'squad.db')
            m.PINS['binary'].verify()
            process=await asyncio.create_subprocess_exec(str(m.BINARY),'--env-file','/dev/null','--data-dir','room','sessions','delete',identifier,'--yes',cwd=home,
                env=provider.env(home,**{variable:str(library),'SQUAD_E2E_DELETE_RECEIPT_BARRIER':str(gate)}),stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.PIPE)
            try:
                for _ in range(2000):
                    if (gate/'entered').is_file() or process.returncode is not None:break
                    await asyncio.sleep(.005)
                if not (gate/'loaded').exists():raise m.NeedsDevBuild('binary did not allow the process receipt-open observer')
                m.check((gate/'entered').is_file(),'receipt observer loaded but never intercepted the real receipt open')
                flags=int((gate/'entered').read_text())
                unchanged=rows(directory/'squad.db')==before
                receipt=directory/'.deleted';receipt.write_text('DO_NOT_OVERWRITE_EXISTING_RECEIPT')
                (gate/'release').write_text('continue')
                out,err=await asyncio.wait_for(process.communicate(),30)
                m.DELETE_SAFETY_EVIDENCE.append({'feature':m.ACTIVE_FEATURE.get(),'openFlags':flags,
                    'exclusiveCreate':bool(flags & os.O_EXCL and flags & os.O_CREAT),
                    'observerPlatform':sys.platform,'observerSha256':hashlib.sha256(library.read_bytes()).hexdigest(),
                    'dataUnchangedBeforeOpen':unchanged,'exitCode':process.returncode,
                    'existingReceiptPreserved':receipt.is_file() and receipt.read_text()=='DO_NOT_OVERWRITE_EXISTING_RECEIPT'})
                invariant(m,flags & os.O_EXCL and flags & os.O_CREAT,'receipt syscall did not use exclusive creation')
                invariant(m,unchanged,'conversation was scrubbed before the exclusive receipt was secured')
                invariant(m,process.returncode!=0,'receipt collision was accepted')
                invariant(m,receipt.is_file() and receipt.read_text()=='DO_NOT_OVERWRITE_EXISTING_RECEIPT','receipt collision removed or truncated the existing entry')
                invariant(m,rows(directory/'squad.db')==before,'receipt collision changed conversation or spending')
            finally:
                (gate/'release').write_text('continue')
                if process.returncode is None:process.kill();await process.wait()
