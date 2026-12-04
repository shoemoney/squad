"""Case ownership and cleanup for process-backed async contexts."""
import asyncio
import contextvars
import os

SCOPE=contextvars.ContextVar('squad_case_scope',default=None)
LEASES={}


def install_factory(loop):
    def factory(loop,coro,context=None,**kwargs):
        task=asyncio.Task(coro,loop=loop,context=context,**kwargs)
        task.squad_scope=context.get(SCOPE) if context is not None else SCOPE.get()
        return task
    loop.set_task_factory(factory)


def owner(m):return SCOPE.get(),m.ACTIVE_FEATURE.get()


def assert_owner(resource,m):
    if getattr(resource,'case_owner',owner(m))!=owner(m):
        raise AssertionError('async entry belongs to another case')


async def close(resource):
    process=getattr(resource,'process',None)
    if process is not None:
        if process.returncode is None:
            process.terminate()
            try:await asyncio.wait_for(process.wait(),2)
            except asyncio.TimeoutError:
                process.kill();await process.wait()
        else:await process.wait()
    pending=getattr(resource,'pending',None)
    if isinstance(pending,dict):
        for future in pending.values():
            if not future.done():future.cancel()
            elif not future.cancelled():future.exception()
        pending.clear()
    elif isinstance(pending,str):
        # TerminalProcess keeps undecoded terminal text here, not RPC futures.
        resource.pending=''
    tasks=[getattr(resource,name,None) for name in ('reader','drain')]
    tasks=[task for task in tasks if task is not None]
    for task in tasks:
        if not task.done():task.cancel()
    if tasks:await asyncio.gather(*tasks,return_exceptions=True)
    log=getattr(resource,'error_log',None)
    if log is not None:log.close()
    master=getattr(resource,'master',None)
    if master is not None:
        asyncio.get_running_loop().remove_reader(master)
        try:os.close(master)
        except OSError:pass
        resource.master=None
    LEASES.pop(id(resource),None)


def manage(cls,m):
    enter,exit=cls.__aenter__,cls.__aexit__
    async def managed_enter(self):
        self.case_owner=owner(m);LEASES[id(self)]=self
        try:return await enter(self)
        except BaseException:
            await close(self)
            raise
    async def managed_exit(self,*args):
        try:return await exit(self,*args)
        finally:await close(self)
    cls.__aenter__,cls.__aexit__=managed_enter,managed_exit


async def finish(scope):
    leaks=[r for r in LEASES.values() if r.case_owner[0]==scope]
    for resource in leaks:await close(resource)
    await asyncio.sleep(0)
    tasks=[t for t in asyncio.all_tasks() if t is not asyncio.current_task() and
           getattr(t,'squad_scope',None)==scope and not t.done()]
    for task in tasks:task.cancel()
    if tasks:await asyncio.gather(*tasks,return_exceptions=True)
    if leaks or tasks:
        raise AssertionError(f'case leaked {len(leaks)} async entries and {len(tasks)} tasks; cleaned before next case')
