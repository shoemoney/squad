import json,os,subprocess as sp,sys,hashlib
from pathlib import Path
sys.path.insert(0,str(Path.cwd()/'scripts/release'))
import verify_release as v
base=Path(__file__).resolve().parent; report=base/'dual-six'
data=json.loads((report/'summary.json').read_text()); work=Path(data['sandbox']);binary=work/'development-squad'
commit=data['release_tag_commit'];sha=v.digest(binary)
env=dict(HOME=str(work/'home'),PATH=str(work/'harness-bin')+':'+v.FACTORY,TMPDIR=str(work/'tmp'),TERM='xterm-256color',SHELL='/bin/bash',LANG='C',SQUAD_CATALOG='off',SQUAD_PING='off',HTTP_PROXY='http://127.0.0.1:9',HTTPS_PROXY='http://127.0.0.1:9',NO_PROXY='127.0.0.1,localhost',SQUAD_BIN=str(binary),SQUAD_E2E_FIXTURE=str(work/'fixture/mock_openrouter'),SQUAD_E2E_PROVIDER=str(work/'fixture/mock_openrouter'),SQUAD_E2E_PTY_HARNESS=str(work/'supplied-pty_harness'),SQUAD_SOURCE_COMMIT=commit,SQUAD_E2E_EXPECT_BINARY_SOURCE_COMMIT=commit,SQUAD_E2E_EXPECT_BINARY_SHA256=sha,SQUAD_E2E_EXPECT_BINARY_VERSION='1.0.0')
v.development_identity(sp.check_output([str(binary),'--version'],env=env,text=True),commit,'v1.0.0')
selected=['slice-d:result-'+name+'-'+size for name in ('ask','forge','grill') for size in ('80x24','120x36')]
command=['/bin/bash',str(work/'source-tui/scripts/e2e/run-tui.sh'),'--output',str(report/'tui-companion-recheck'),'--workers','6','--source-commit',commit,'--only',*selected]
with (report/'suite-tui-companion-recheck.log').open('w') as log:
 log.write('$ '+' '.join(command)+'\n');log.flush();rc=sp.call(command,env=env,cwd=work/'source-tui',stdout=log,stderr=sp.STDOUT)
raw=json.loads((report/'tui-companion-recheck/results.json').read_text());v.check_candidate(raw,binary,sha)
actual={j['journey']:j['status'] for j in raw['journeys']};assert set(actual)==set(selected),actual
assert all(status=='PASS' for status in actual.values()),actual
assert v.digest(binary)==sha
receipt=dict(diagnostic=True,selectedJourneys=selected,executedJourneys=actual,exit=rc,explanation='Diagnostic subset reports unselected features NOT_RUN; the full owner verdict remains unchanged.',binary=str(binary),sha256=sha,sourceCommit=commit)
(report/'companion-recheck-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(receipt)
