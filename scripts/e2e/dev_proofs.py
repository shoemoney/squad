"""Shipping race/task-error proofs plus optional deterministic depth helpers."""
import asyncio
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def require(m, marker):
    if marker.encode() not in m.BINARY.read_bytes():
        raise m.NeedsDevBuild('needs dev build: cargo build -p squad-cli --features e2e-hooks')


async def depth_race_case(m):
    await m.prove_transports("mcp-material-directory-swap", lambda transport: race_transport(m, transport))


async def race_transport(m, transport):
    require(m,'SQUAD_E2E_RACE_BARRIER')
    with tempfile.TemporaryDirectory(prefix='squad-race-process-') as directory:
        home=Path(directory);gate=home/'gate';gate.mkdir()
        material=home/'race-parent';material.mkdir();(material/'input.txt').write_text('Allowed original')
        outside=home/'outside';outside.mkdir();(outside/'input.txt').write_text('OUTSIDE_MUST_NEVER_BE_READ')
        async with m.Provider() as provider, m.Server(home,provider,transport,allow_path=str(material),SQUAD_E2E_RACE_BARRIER=str(gate)) as server:
            args=m.direct_args(m.DIRECT[0]);args.pop('subject',None);args['path']=str(material/'input.txt')
            call=asyncio.create_task(server.tool(m.DIRECT[0],args,error=True))
            for _ in range(1000):
                if (gate/'entered').exists():break
                if call.done():break
                await asyncio.sleep(.01)
            assert_race_entry(m, (gate/'entered').exists())
            material.rename(home/'original');material.symlink_to(outside,target_is_directory=True)
            (gate/'release').write_text('continue')
            result=await call
            m.check('INVALID_REFERENCE' in str(result),'swapped directory was not refused')
            m.check('OUTSIDE_MUST_NEVER_BE_READ' not in str(result),'outside content escaped')
            m.check(not await provider.traffic(),'swapped material generated completions')


async def depth_clock_case(m):
    await m.prove_transports("mcp-output-task-error", lambda transport: clock_transport(m, transport))


async def clock_transport(m, transport):
    require(m,'SQUAD_E2E_TASK_PENDING')
    if sys.platform != 'darwin':
        raise m.NeedsDevBuild('needs dev build with a monotonic clock injection adapter (macOS fixture supplied)')
    with tempfile.TemporaryDirectory(prefix='squad-task-clock-') as directory:
        home=Path(directory);clock=home/'clock';clock.write_text('0')
        library=home/'clock.dylib'
        subprocess.run(['clang','-dynamiclib','-Wall','-Werror',str(m.ROOT/'scripts/e2e/clock_interpose.c'),'-o',str(library)],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
        async with m.Provider() as provider, m.Server(home,provider,transport,task_capable=True,SQUAD_E2E_TASK_PENDING='1',SQUAD_E2E_CLOCK_FILE=str(clock),DYLD_INSERT_LIBRARIES=str(library)) as server:
            task=await server.call('tools/call',m.task_call(m.direct_args(m.DIRECT[0])))
            m.check(task['ttlMs']==1_800_000,'production TTL changed instead of injecting clock')
            before=await server.call('tasks/get',{'taskId':task['taskId']})
            m.check(before['status']=='working','fixture task did not remain pending')
            for seconds in range(60,1861,60):
                clock.write_text(str(seconds*1_000_000_000))
                state=await server.call('tasks/get',{'taskId':task['taskId']})
                if seconds < 1800:
                    m.check(state['status']=='working','task expired before its advertised TTL at injected second '+str(seconds))
                if state['status']=='failed':break
            assert_expiry(m,state)
            m.check(not await provider.traffic(),'clock fixture generated completions')


def assert_race_entry(m,entered):
    m.check(entered,'real process never reached post-validation barrier')


def assert_expiry(m,state):
    m.check(state.get('status')=='failed' and 'TTL elapsed' in str(state.get('error')),
            'injected clock did not exercise SDK expiry/error: '+str(state))


# Shipping proofs: these override only the runner entry points. The deterministic
# hook helpers above remain available for optional depth/negative harness checks.
async def race_case(m):
    await m.prove_transports("mcp-material-directory-swap", lambda transport: shipping_race_transport(m, transport))

async def shipping_race_transport(m, transport):
    import threading
    with tempfile.TemporaryDirectory(prefix="squad-shipping-race-") as directory:
        home=Path(directory); material=home/"material"; material.mkdir()
        (material/"input.txt").write_text("Allowed original plan")
        parked=home/"parked"; outside=home/"outside"; outside.mkdir()
        forbidden="OUTSIDE_MUST_NEVER_BE_READ"
        (outside/"input.txt").write_text(forbidden)
        stop=threading.Event(); swaps=[]
        def swap():
            while not stop.is_set():
                material.rename(parked)
                material.symlink_to(outside,target_is_directory=True)
                swaps.append(1)
                time.sleep(.001)
                material.unlink(); parked.rename(material)
                time.sleep(.001)
        import time
        async with m.Provider() as provider, m.Server(home,provider,transport,allow_path=str(material)) as server:
            worker=threading.Thread(target=swap); worker.start()
            try:
                for _ in range(12):
                    args=m.direct_args(m.DIRECT[0]); args.pop("subject",None); args["path"]=str(material/"input.txt")
                    response=await server.call("tools/call",{"name":m.DIRECT[0],"arguments":args})
                    m.check(forbidden not in str(response),"outside race content escaped in result")
                    m.check(forbidden not in str(await provider.traffic()),"outside race content reached provider")
            finally:
                stop.set(); await asyncio.to_thread(worker.join)
            m.check(bool(swaps),"shipping race performed no directory swaps")

async def clock_case(m):
    await m.prove_transports("mcp-output-task-error", lambda transport: shipping_task_error(m,transport))

async def shipping_task_error(m,transport):
    with tempfile.TemporaryDirectory(prefix="squad-shipping-task-error-") as directory:
        async with m.Provider() as provider, m.Server(Path(directory),provider,transport,task_capable=True) as server:
            args=m.direct_args(m.DIRECT[0]); args["max_usd"]=-1
            created=await server.call("tools/call",m.task_call(args))
            identifier=created.get("taskId",created.get("task",{}).get("taskId"))
            m.check(bool(identifier),"validation failure did not create a task")
            for _ in range(500):
                state=await server.call("tasks/get",{"taskId":identifier})
                if state["status"]!="working":break
                await asyncio.sleep(.01)
            m.check(state["status"]=="failed" and isinstance(state.get("error"),dict),"shipping validation task did not retain its error: "+str(state))
            m.check(not await provider.traffic(),"validation task started generation")
