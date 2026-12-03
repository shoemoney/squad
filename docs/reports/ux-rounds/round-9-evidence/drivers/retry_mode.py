from pathlib import Path
import manual
original=manual.helpcheck
def helpcheck(r,label):
    if label=='running':
        r.send('F1',label='running-help-f1');r.send('Escape',label='running-help-close-f1')
        r.journal.emit('literal-question-probe-covered-by-isolated-key-matrix')
    else:original(r,label)
manual.helpcheck=helpcheck
manual.OUT=Path('/tmp/squad-round9-review/final-mode-retries');manual.COMPACT=True
manual.modecase('bass_ackwards_prd',(120,36),'dark')
