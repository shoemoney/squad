#!/usr/bin/python3
"""Round-six reading budget gate; invoked by hold-check.py."""
import json,math,re,subprocess,sys
from pathlib import Path
TOKEN=r"[A-Za-z0-9]+(?:[-'./:][A-Za-z0-9]+)*"
def bounds(words,actual,opaque=True):
 required=max(2.5,words/3)
 return dict(words=words,required_seconds=round(required,3),maximum_seconds=round(required+1,3),stable_seconds=actual,opaque=opaque,pass_=words<=35 and required-.001<=actual<=required+1.001 and opaque)
def timing_bounds(payoff_begins,duration,prior_duration):
 return payoff_begins<duration*.6 and duration<=prior_duration+.001
def main():
 root=Path(sys.argv[1]);clip=sys.argv[3] if len(sys.argv)==4 and sys.argv[2]=='--clip' else None;rows=[];failures=[];payoffs=[];samples=[]
 from PIL import ImageFont
 font='/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf';lf=ImageFont.truetype(font,32);rf=ImageFont.truetype(font,26);left=24+lf.getbbox('offline fixture · Squad v0.8.0')[2]
 for path in sorted(root.glob('*/timeline.json')):
  name=path.parent.name
  if clip and name!=clip:continue
  t=json.loads(path.read_text());assert t['schema']==6
  for z in t['zooms']:
   count=0
   for i,p in enumerate(z['panel_layout']):
    source=path.parent/'window-sources'/f'{z["moment"]}-panel-{i}.png';text=subprocess.check_output(['tesseract',str(source),'stdout','--psm','6'],stderr=subprocess.DEVNULL,text=True);count+=len(re.findall(TOKEN,text))
   actual=round(z['end']-z['start']-.4-(0 if z.get('hold_end') else .4),3);row=dict(clip=name,moment=z['moment'],**bounds(count,actual,z.get('opaque',False)),ocr_words_match_timeline=count==z['word_count']);row['pass_'] &= row['ocr_words_match_timeline'];rows.append(row)
   if not row['pass_']:failures.append(f'{name}/{z["moment"]}: reading budget')
   a=t['anchors'][z['moment']];at=a['output_frame']/t['fps'];ok=z['stable_start']-.001<=at and at+1<=z['stable_end']+.001;samples.append(dict(clip=name,moment=z['moment'],whole_strip_in_full_size_hold=ok))
   if not ok:failures.append(name+'/'+z['moment']+': key strip outside stable hold')
  duration=t['output_frame_count']/t['fps'];p=t.get('payoff',{});ok=bool(p.get('name')) and timing_bounds(p['begins'],duration,t['round_5_duration']);payoffs.append(dict(clip=name,payoff=p,duration=duration,deadline_seconds=round(duration*.6,3),round_5_limit=t['round_5_duration'],pass_=ok))
  if not ok:failures.append(name+': payoff deadline or round-five duration')
  for frame in range(t['output_frame_count']):
   at=frame/t['fps'];labels=[b['text'] for b in t.get('badges',[]) if b['start']<=at<b['end']]
   if any(z['start']<=at<z['end'] for z in t['zooms']):labels.append('zoom')
   for c in t['cuts']:
    if c['output_frame']/t['fps']<=at<c['output_frame']/t['fps']+1.8:labels.append(('TIME CUT' if c['kind']=='wait' else 'CUT')+f" {c['removed_seconds']:g} s")
   if labels and t['source_width']-64-rf.getbbox(' · '.join(labels))[2]<left+24:failures.append(f'{name}: caption collision at frame {frame}')
 result=dict(pass_=bool(rows) and not failures,method='OCR every original raster panel. At most 35 words (alphanumeric tokens, including scores and shortcut letters). Stable reading time = max(2.5, words/3), with at most one second extra; 0.4-second eases excluded. Named payoff begins at full card size before 60%; clip never exceeds its round-five length.',checks=rows,payoffs=payoffs,key_strip_samples=samples,failures=failures);result['pass']=result.pop('pass_');(root/'checks').mkdir(exist_ok=True);target=root/clip/'hold-check.json' if clip else root/'checks/hold-check.json';target.write_text(json.dumps(result,indent=2)+'\n');print('Round-six hold gate:',len(rows),'cards;',len(failures),'failures');raise SystemExit(0 if result['pass'] else 1)
if __name__=='__main__':main()
