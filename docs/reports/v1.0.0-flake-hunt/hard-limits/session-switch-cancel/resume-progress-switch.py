import json,re
from pathlib import Path
out=Path('docs/reports/v1.0.0-flake-hunt/hard-limits/session-switch-cancel');gate=out/'gate';meta=gate/'meta.json'
if not meta.exists():
 current=None;blocks=[]
 for line in (gate/'command.log').read_text(errors='replace').splitlines():
  if re.match(r'^\s+Running (?:unittests|tests/)',line) or re.match(r'^\s*Doc-tests ',line):
   if current and 'counts' in current:blocks.append(current)
   current={'target':line.strip()}
  m=re.search(r'test result: \w+\. (\d+) passed; (\d+) failed;',line)
  if m and current is not None:current['counts']=(int(m[1]),int(m[2]))
 print('Gate completed-target passes:',sum(b['counts'][0] for b in blocks),'failures:',sum(b['counts'][1] for b in blocks),'current:',current['target'] if current else 'compiling')
 print('\n'.join((gate/'command.log').read_text(errors='replace').splitlines()[-2:]))
else:
 m=json.loads(meta.read_text());print('Gate:',m['exit_code'],m['duration_s'],'source',m['source'])
 for p in sorted((out/'loaded').glob('confirmation-*.meta.json')) if (out/'loaded').exists() else []:
  r=json.loads(p.read_text());print(p.name,r['exit_code'],r['duration_s'])
 if (out/'loaded').exists():
  live=list((out/'loaded').glob('verification-*.log'))
  if live:print('\n'.join(live[-1].read_text(errors='replace').splitlines()[-3:]))
 print('\n'.join((out/'pipeline.log').read_text(errors='replace').splitlines()[-2:]))
