"""Independent consumer observations for CLI flags and accepted environment values."""
from collections import Counter
from decimal import Decimal
from datetime import datetime
import json
import re
import sqlite3


def text(request):
    return ' '.join(' '.join(str(message.get('content', '')).split()) for message in request['body'].get('messages', []))


def install(m):
    @m.case('notice_channels')
    def notice_channels(room):
        room.data.mkdir()
        marker = room.data / 'writer-version.json'
        marker.write_text(json.dumps({'version': '999.0.0'}))
        room.invoke('sessions', '--json', json_output=True)
        out = room.invoke('sessions')
        assert '999.0.0' in out.stderr
        out = room.invoke('sessions', '--quiet')
        assert not out.stdout and not out.stderr
        room.invoke('send', '@member0 writer notice', '--json', json_output=True)
        room.invoke('send', '@member0 upgrade notice', '--json', env={'SQUAD_MODEL_PERPLEXITY': None}, json_output=True)
        assert json.loads(marker.read_text())['version'] == '999.0.0'
        assert list(room.data.glob('notice-v*-default-roster')), 'upgrade branch was not exercised'

    @m.case('quota_output')
    def quota_output(room):
        assert '7 daily free quota paused' in room.invoke('--help').stdout
        for name, flags in [('text', ()), ('json', ('--json',)), ('quiet', ('--quiet',)), ('quiet-json', ('--quiet','--json'))]:
            child = room.fork(name)
            room.recorder.quota = False
            child.invoke('send', '@member0 saved before quota', '--json', json_output=True)
            with child.db() as db:
                saved = db.execute("SELECT id,payload FROM events WHERE kind='message.final'").fetchall()
            assert saved
            room.recorder.quota = True
            start = len(room.traffic())
            out = child.invoke('send', '@member0 quota test', *flags, code=7)
            if '--json' in flags:
                assert not out.stderr
                records = [json.loads(line) for line in out.stdout.splitlines()]
                error = m.json_error(records, 'RATE_LIMITED')['error']
                assert records[-1]['type']=='error' and error['retryable'] is False
                assert round(datetime.fromisoformat(error['quotaResetAt'].replace('Z','+00:00')).timestamp()*1000)==room.recorder.quota_reset_ms
                assert error['resumeCommand']=='squad -r'
            elif '--quiet' in flags:
                assert not out.stdout and not out.stderr
            else:
                assert out.stderr.count('Account daily free-request quota exhausted;')==1
                assert 'Wait (recommended):' in out.stderr and 'squad -r' in out.stderr
            assert room.chat(start, stream=True), 'quota was not received from the provider'
            with child.db() as db:
                assert db.execute("SELECT id,payload FROM events WHERE kind='message.final'").fetchall()==saved
            count = len(room.chat())
            child.invoke('export', 'room', '--json', json_output=True)
            assert len(room.chat())==count, 'offline retained output export dispatched provider work'
        room.observations['quotaDispatches'] = room.chat()
        room.recorder.quota = False

    @m.case('network_policy')
    def network_policy(room):
        def child_exit(child):
            return child.commands[-1]['exit']
        def send(child, *flags, env=None, code=0):
            start = len(room.traffic())
            result = child.invoke(*flags, 'send', '@member0 network policy', '--json', env=env, code=code, json_output=True)
            return [r for r in room.traffic(start) if room.recorder.is_ping(r)], result
        baseline = room.fork('baseline', {'SQUAD_PING':'on'})
        pings, _ = send(baseline)
        assert pings, 'enabled fresh startup sent no pings'
        expected = {r['body']['model'] for r in pings}
        assert len(pings)==len(expected)
        for flag in ('--no-ping','--skip-ping'):
            child = room.fork(flag[2:], {'SQUAD_PING':'on'})
            suppressed, _ = send(child, flag)
            assert not suppressed, (flag, suppressed)
        cached, _ = send(baseline)
        assert not cached, 'fresh successful ping cache was not reused'
        for flag in ('--ping','--force-ping'):
            forced, _ = send(baseline, flag)
            assert {r['body']['model'] for r in forced}==expected and len(forced)==len(expected), (flag, forced)
        expired, _ = send(baseline, env={'SQUAD_PING_CACHE_TTL_SECONDS':'0'})
        assert {r['body']['model'] for r in expired}==expected, expired
        off = room.fork('env-off', {'SQUAD_PING':'off'})
        skipped, _ = send(off)
        assert not skipped
        room.recorder.ping_delay = 2
        short = room.fork('timeout-short', {'SQUAD_PING':'on', 'SQUAD_PING_TIMEOUT_SECONDS':'1'})
        _, failure = send(short, code=None)
        assert child_exit(short) != 0, failure
        assert any('tim' in json.dumps(record).lower() for record in failure), failure
        long = room.fork('timeout-long', {'SQUAD_PING':'on', 'SQUAD_PING_TIMEOUT_SECONDS':'5'})
        send(long)
        room.recorder.ping_delay = 0
        catalog = room.fork('catalog', {'SQUAD_CATALOG':'on'})
        urls = {'SQUAD_TEST_CATALOG_MODELS_URL':room.env['OPENROUTER_BASE_URL']+'models',
                'SQUAD_TEST_CATALOG_HINTS_URL':room.env['OPENROUTER_BASE_URL']+'catalog.json'}
        catalog.env.update(urls)
        def fetches(*args):
            start = len(room.traffic())
            catalog.invoke(*args, '--json', json_output=True)
            return [r for r in room.traffic(start) if r['method']=='GET' and not r['path'].startswith('/fixture/')]
        first = fetches('catalog')
        assert {r['path'] for r in first}=={'/api/v1/models','/api/v1/catalog.json'}, first
        assert not fetches('catalog'), 'still-fresh catalog cache was not reused'
        refreshed = fetches('catalog','--refresh')
        assert {r['path'] for r in refreshed}=={'/api/v1/models','/api/v1/catalog.json'}, refreshed
        assert not fetches('--no-catalog-update','catalog','--refresh'), 'catalog suppression failed while enabled'
        room.observations['networkPolicy'] = dict(pingModels=sorted(expected), initialCatalog=first, refresh=refreshed)

    @m.case('environment_cache')
    def environment_cache(room):
        # A paid alias probe needs its own advertised price before dispatch.
        room.recorder.catalog_aliases['~fixture/member0']='fixture/member0'
        child = room.fork('aliases', {'SQUAD_MODEL_MEMBER0':'~fixture/member0','SQUAD_ALIAS_CACHE_TTL_SECONDS':'900'})
        def aliases(env=None):
            start = len(room.traffic())
            # Opening the room resolves member identities. The roster command
            # observes that setup without creating a separate paid reply.
            child.invoke('send', '/who', '--json', env=env, json_output=True)
            probes = [r for r in room.chat(start) if (r.get('body') or {}).get('model','').startswith('~')]
            assert all(r['body']['provider']['max_price'] == {'prompt': 1, 'completion': 2, 'request': 0}
                       for r in probes), probes
            return probes
        assert aliases(), 'fresh alias did not probe'
        assert not aliases(), 'fresh alias success was not reused'
        expired = aliases({'SQUAD_ALIAS_CACHE_TTL_SECONDS':'0'})
        assert expired, 'zero alias TTL did not reach resolver'
        room.observations['aliasReprobe'] = expired

    @m.case('environment_log')
    def environment_log(room):
        child = room.fork('logging', {'SQUAD_LOG_LEVEL':'debug'})
        child.invoke('send','@member0 debug log','--json',json_output=True)
        log = child.data/'logs/squad.jsonl'
        before = log.read_bytes()
        records = [json.loads(line) for line in before.splitlines()]
        assert any(r['level']=='DEBUG' and r['target'].startswith('squad_') for r in records), records
        child.invoke('send','@member0 disabled log','--json',env={'SQUAD_LOG_LEVEL':'off'},json_output=True)
        assert log.read_bytes()==before, 'off did not suppress log writes'
        room.observations['logLevels'] = sorted({r['level'] for r in records})

    environment_values = {'SQUAD_USER_NAME':'D7-HUMAN-437','SQUAD_PERSONA_MEMBER0':'D7-PERSONA-829',
              'SQUAD_REASONING_EFFORT':'low','SQUAD_REASONING_EFFORT_MEMBER0':'high',
              'SQUAD_JUDGE_MODEL':'fixture/member5','SQUAD_JUDGE_REASONING_EFFORT':'medium',
              'SQUAD_ROOM_WORDS':'73','SQUAD_TURN_WORDS':'71','SQUAD_FINAL_TURN_WORDS':'79','SQUAD_PLAN_WORDS':'997'}

    @m.case('environment_effects')
    def environment_effects(room):
        child = room.fork('effects',environment_values)
        start = len(room.traffic())
        child.invoke('send','@member0 consumer proof','--json',json_output=True)
        member = [r for r in room.chat(start,stream=True) if r['body']['model']=='fixture/member0']
        assert member and member[-1]['body']['reasoning']['max_tokens']==8192, member
        content = text(member[-1])
        assert 'D7-HUMAN-437' in content and 'D7-PERSONA-829' in content and '73 words' in content, content
        start = len(room.traffic())
        child.invoke('send','@member1 global reasoning','--json',json_output=True)
        global_requests = room.chat(start,stream=True)
        assert global_requests and all(r['body']['reasoning']['max_tokens']==1024 for r in global_requests), global_requests
        room.observations['environmentRequests'] = dict(
            member=member[-1]['body'], globalMember=[r['body'] for r in global_requests])

    @m.case('environment_debate')
    def environment_debate(room):
        start = len(room.traffic())
        debate_room = room.fork('word-turns', environment_values)
        m.mode_run(debate_room,'debate',material='@member0 @member1 $debate D7 compare designs @judge')
        debate = room.chat(start,stream=True)
        assert any('71 words' in text(r) for r in debate), debate
        assert any('79 words' in text(r) for r in debate), debate
        judges = [r for r in debate if r['body']['model']=='fixture/member5']
        assert judges and any(r['body']['reasoning']['max_tokens']==4096 for r in judges), judges
        room.observations['environmentRequests'] = dict(
            judge=[r['body'] for r in judges], debate=[r['body'] for r in debate])

    @m.case('environment_plan')
    def environment_plan(room):
        grill = room.fork('plan-words', dict(environment_values,SQUAD_GRILL_ROUNDS='1'))
        start = len(room.traffic())
        m.mode_run(grill,'grill',material='@member0 @member1 $grill D7 plan a service')
        plans = room.chat(start,stream=True)
        # Grill targets half its configured ceiling to leave room for a complete rebuild.
        target = int(environment_values['SQUAD_PLAN_WORDS']) // 2
        assert any(f'{target} words' in text(r) for r in plans), plans
        room.observations['environmentRequests'] = dict(plan=[r['body'] for r in plans])

    @m.case('judge_fallback')
    def judge_fallback(room):
        child = room.fork('fallback',{'SQUAD_JUDGE_MODEL':'fixture/member0','SQUAD_JUDGE_FALLBACKS':'member3,member2'})
        start = len(room.traffic())
        m.mode_run(child,'debate',material='@member0 @member1 $debate D7 fallback order @judge')
        calls = room.chat(start,stream=True)
        judges = [r for r in calls if r['body']['model'] not in ('fixture/member0','fixture/member1')]
        assert judges and {r['body']['model'] for r in judges}=={'fixture/member3'}, judges
        room.observations['fallbackRequests'] = [r['body'] for r in judges]


def paid_proofs(room):
    def spent():
        ledger = room.data/'squad.db'
        if not ledger.is_file():
            return 0
        with sqlite3.connect(ledger) as db:
            return db.execute('SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily').fetchone()[0]
    def prove(args, expected, cap, skipped=()):
        start = len(room.traffic())
        before = spent()
        records = room.invoke('catalog','prove',*args,'--max-usd',cap,'--json',json_output=True)
        output = records[0]['text']
        patch = json.loads(output.split('RFC 7396 JSON merge patch for catalog.json:\n')[1].split('\nNext:')[0])['models']
        assert set(patch)==set(expected), (expected, patch, output)
        assert all(value['proven'][key] is True for value in patch.values() for key in ('ballot','attack','ruling','revise')), patch
        calls = room.chat(start)
        counts = Counter(r['body']['model'] for r in calls)
        assert counts==Counter({model:4 for model in expected}) and all(r['status']==200 for r in calls), calls
        delta = spent()-before
        assert 0 < delta <= int(Decimal(cap)*1000000), (cap, delta, calls)
        assert delta==len(calls)*45, (delta,len(calls))
        for model in skipped:
            assert model+'  skipped (remaining budget insufficient)' in output
            assert not counts[model]
        return dict(args=list(args),cap=cap,models=sorted(patch),calls=counts,spentMicros=delta)
    cheap = [f'fixture/member{i}' for i in range(6)]+['fixture/judge']
    results = [prove(('--cheap',),cheap,'0.25'),
               prove(('fixture/member2','fixture/member4'),['fixture/member2','fixture/member4'],'0.05'),
               prove(('--cheap',),['fixture/judge'],'0.00085',[f'fixture/member{i}' for i in range(6)])]
    room.observations['paidProofs'] = results
