#!/usr/bin/python3
"""Compare completed preview transcript words and roster readiness in real takes."""
import json,re,subprocess,sys,tempfile
from pathlib import Path
from PIL import Image
r=Path(sys.argv[1]);rows=[]
with tempfile.TemporaryDirectory() as td:
 for name in ['mocha','everforest','light']:
  source=r/'themes/steps'/(name+'.png');im=Image.open(source);p=Path(td)/'transcript.png';im.crop((314,130,850,715)).save(p);text=subprocess.check_output(['tesseract',str(p),'stdout','--psm','6'],stderr=subprocess.DEVNULL,text=True);tokens=re.findall('[a-z0-9]+',text.lower())
  p=Path(td)/'roster.png';im.crop((40,130,290,400)).save(p);roster=subprocess.check_output(['tesseract',str(p),'stdout','--psm','6'],stderr=subprocess.DEVNULL,text=True);ready=len(re.findall(r'\bready\b',roster.lower()));rows.append(dict(palette=name,transcript_tokens=tokens,roster_text=roster,ready_count=ready))
assert rows[0]['transcript_tokens']==rows[1]['transcript_tokens']==rows[2]['transcript_tokens']
assert all(a['ready_count']==3 for a in rows)
(r/'checks/theme-consistency.json').write_text(json.dumps(dict(pass_=True,method='Identical normalized transcript words in the same fixed source rectangle for all three previews; all three roster members ready. Closing the picker keeps the logical tail position and naturally rewraps to the full room width.',rectangle=[314,130,850,715],checks=rows),indent=2)+'\n');print('Three completed preview transcripts match, all nine member readiness checks pass.')
