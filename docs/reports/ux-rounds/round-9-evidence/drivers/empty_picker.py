from pathlib import Path
import special as s
from manual import paste,helpcheck
s.OUT=Path('/tmp/squad-round9-review/empty-picker')
def journey(r):
    r.launch();r.wait('setup.key');paste(r,r.fixture.env['OPENROUTER_API_KEY'],'masked-key');r.send('Enter',label='validate');r.wait(lambda x:x.get('id')=='setup.picker' and x.get('problem'),35);r.shot('no-models');helpcheck(r,'no-models');r.send('Enter',label='enter-with-no-default')
    r.fixture.restart('wizard-free');r.send('r',label='retry-recovered-provider');r.wait(lambda x:x.get('id')=='setup.picker' and not x.get('problem'),35);r.shot('working-models');r.send('Enter',label='save-working-roster');r.wait('wizard.start');r.shot('recovered-room');return r.state()
for size in [(80,24),(120,36)]:
    for theme in ['dark','light-matched']:s.run_case('no-models-help-recovery',size,theme,journey,scenario='wizard-all-fail',setup=True)
(s.OUT/'done').write_text('done\n')
