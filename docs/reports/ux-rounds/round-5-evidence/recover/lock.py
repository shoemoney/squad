from drive import *
r=Room('happy');s=r.s;enter(s,'@member0 hello');time.sleep(2)
# same room via resume, same data directory
script=(r.root/'second.sh');script.write_text(r.script.read_text().replace('--data-dir '+str(r.root/'data'),'--data-dir '+str(r.root/'data')+' -r'))
tm('new-session','-d','-s','same-room','-x','80','-y','24','bash '+str(script));time.sleep(2);cap('same-room','same-room--locked');cap(s,'same-room--original');tm('kill-session','-t','same-room');r.close()
# Restore the already observed, gracefully cancelled room using only a new fixture URL.
starts=[json.loads(x) for x in (E/'actions.jsonl').read_text().splitlines() if '"start"' in x]
old=next(x for x in starts if x['session']=='r2044258')
r=Room('happy');tm('kill-session','-t',r.s)
import shutil
shutil.rmtree(r.root/'data');shutil.copytree(pathlib.Path(old['root'])/'data',r.root/'data');r.launch(resume=True);cap(r.s,'cancelled-stable--advice');key(r.s,'F6','Up','Up');time.sleep(.3);cap(r.s,'cancelled-stable--selected');key(r.s,'t');time.sleep(.3);cap(r.s,'cancelled-stable--refused');r.close()
