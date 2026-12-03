import time,json
from pathlib import Path
import manual
BASE=Path('/tmp/squad-round9-review')
original=manual.helpcheck
def helpcheck(r,label):
    if label=='running':
        r.send('F1',label='running-help-f1');r.send('Escape',label='running-help-close-f1');r.journal.emit('literal-question-probe-covered-by-isolated-key-matrix')
    else:original(r,label)
manual.helpcheck=helpcheck;manual.COMPACT=True;manual.OUT=BASE/'final-mode-retries'
while len(list((BASE/'final-modes').glob('*/*/review.json')))<76:time.sleep(2)
time.sleep(1)
for p in sorted((BASE/'final-modes').glob('*/*/review.json')):
    r=json.loads(p.read_text())
    if not r.get('error') and 'reader' in r.get('reached',[]):continue
    dest=manual.OUT/p.parent.parent.name/p.parent.name
    if (dest/'review.json').exists():continue
    manual.modecase(r['mode'],tuple(r['size']),r['theme'])
(BASE/'mode-retries-done').write_text('done\n')
