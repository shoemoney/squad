#!/usr/bin/env python3
"""Release-owned contracts layered over the unchanged MCP owner's Python runner."""
import asyncio
import contextlib
import hashlib
import json
from pathlib import Path
import sqlite3
import stat
import sys
import tempfile


def store_bytes(root):
    return {str(p.relative_to(root)):p.read_bytes() for p in sorted(root.rglob('*')) if p.is_file()}

def saved_data_snapshot(root, leases):
    result={}
    for path in sorted(root.rglob('*')):
        if not path.is_file():continue
        name=str(path.relative_to(root));data=path.read_bytes();mode=path.stat().st_mode & 0o777
        if name in leases:
            metadata=path.lstat()
            assert stat.S_ISREG(metadata.st_mode), 'lease is not regular: '+name
            assert data.isdigit() and int(data)>0, 'lease contains more than a process id: '+name
            result[name]=('lease',mode,metadata.st_uid,metadata.st_gid,metadata.st_dev,metadata.st_ino,metadata.st_nlink)
        else:result[name]=('saved',mode,data)
    return result

async def newer_schema(m):
    with tempfile.TemporaryDirectory(prefix='squad-schema-plus-one-') as directory:
        home=Path(directory)
        async with m.Provider() as provider:
            async with m.Server(directory,provider) as server:
                await server.tool('squad_roster',{})
            files=list((home/'room').glob('sessions/*/squad.db'))
            assert len(files)==1, 'shipping process did not create one session database'
            with contextlib.closing(sqlite3.connect(files[0])) as db:
                with db:
                    current=db.execute('PRAGMA user_version').fetchone()[0]
                    assert current==m.CURRENT_SCHEMA, 'seed binary schema differs from selected candidate source'
                    db.execute('PRAGMA user_version='+str(current+1))
            leases=['sessions.lock',str(files[0].parent.relative_to(home/'room')/'main.lock')]
            before=saved_data_snapshot(home/'room',leases)
            server=m.Server(directory,provider,binary=m.BINARY)
            refusal='tool-error'
            try:
                async with server:
                    error=await server.tool('squad_roster',{},error=True)
            except Exception:
                # Session preflight may refuse before MCP initialization. This
                # is valid only with a real nonzero process exit and diagnostic.
                process=getattr(server,'process',None)
                if process is None:raise
                if process.returncode is None:
                    try:await asyncio.wait_for(process.wait(),1)
                    except asyncio.TimeoutError:
                        process.kill();await process.wait()
                        raise AssertionError('MCP startup did not refuse; process remained running')
                assert process.returncode != 0, 'MCP initialization failed without a refusal exit'
                diagnostic=home/'stdio-stderr.log'
                error=dict(message=diagnostic.read_text(errors='replace') if diagnostic.exists() else '')
                refusal='startup-exit-'+str(process.returncode)
                log=getattr(server,'error_log',None)
                if log is not None:log.close()
            assert saved_data_snapshot(home/'room',leases)==before, 'newer-schema refusal changed store bytes, file set or lease permissions'
            message=error.get('message','').lower()
            assert 'newer' in message and 'upgrade' in message, 'newer schema did not produce upgrade refusal'
            m.RELEASE_EVIDENCE['candidatePlusOne']=dict(binary=str(m.BINARY),candidateSchema=current,dataSchema=current+1,refusal=refusal,leaseFiles=leases,storeHashes={k:hashlib.sha256(v[2]).hexdigest() for k,v in before.items() if v[0]=='saved'},unchanged=True)


def install(m):
    async def candidate_plus_one(released=False):
        # The selected candidate is the older build relative to its own N+1 data.
        await newer_schema(m)
    m.newer_schema_case=candidate_plus_one
    original=m.write_report
    def report():
        # Inventory projection may still carry historical v0.8 waivers. These
        # rows receive actual candidate-process evidence, never a waiver.
        m.inventory_results()
        proof=dict(m.RESULTS.get('data-newer-schema-diagnostic',dict(status='NOT_RUN')))
        if proof.get('status')=='PASS' and not m.RELEASE_EVIDENCE.get('candidatePlusOne',{}).get('unchanged'):
            proof.update(status='NOT_RUN',detail='candidate N+1 byte-preservation journey did not execute')
        for key in ('data-older-binary-newer-schema','data-older-binary-newer-schema-contract'):
            if key != 'data-older-binary-newer-schema' and key not in m.RESULTS:continue
            legacy=dict(m.RESULTS.get(key,{}))
            effective = dict(proof)
            if legacy.get('status') == 'FAIL':effective.update(status='FAIL',shipping_contract_observation=proof)
            m.RESULTS[key]=dict(effective,legacy_inventory_projection=legacy,test='data-newer-schema-diagnostic',detail='Candidate opens its own schema N+1; upgrade refusal and complete store byte preservation')
        observations={key:m.RESULTS.get('mcp-'+key+'-startup-no-probes',dict(status='NOT_RUN')) for key in ('stdio','http')}
        status='GAP' if all(r.get('status')=='PASS' for r in observations.values()) else 'FAIL' if any(r.get('status')=='FAIL' for r in observations.values()) else 'NOT_RUN'
        legacy_presence=dict(m.RESULTS.get('mcp-output-presence-error-code',{}))
        if legacy_presence.get('status')=='FAIL':status='FAIL'
        m.RESULTS['mcp-output-presence-error-code']=dict(status=status,legacy_inventory_projection=legacy_presence,shipping_observations=observations,detail='None/errorCode omission is observed on both transports; Some(MODEL_UNAVAILABLE) cannot be emitted by current MCP startup. No non-platform waiver; product exposure/contract owner decision required.')
        # write_report also projects inventory: avoid letting that projection
        # overwrite the executed records just attached.
        projection=m.inventory_results
        m.inventory_results=lambda:None
        try:return original()
        finally:m.inventory_results=projection
    m.write_report=report

if __name__=='__main__':
    import argparse
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('binary');parser.add_argument('--suite-root',type=Path,default=Path(__file__).resolve().parents[2])
    args=parser.parse_args()
    sys.path.insert(0,str(args.suite_root/'scripts/e2e'))
    sys.argv=[str(args.suite_root/'scripts/e2e/mcp_data.py'),args.binary]
    import mcp_data as m
    install(m)
    try:raise SystemExit(asyncio.run(m.main()))
    finally:
        if m.SNAPSHOT is not None:m.SNAPSHOT.cleanup()
