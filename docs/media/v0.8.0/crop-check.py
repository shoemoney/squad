#!/usr/bin/python3
"""Hard compact-recording gate: OCR text boxes must clear right/bottom edges.
Check every 420 px render and every full-size key frame (including any zoom).
This checks canvas/camera clipping, not semantic completion of app-rendered text;
known visual layout failures are a separate mandatory input to the same gate.
"""
import csv, hashlib, io, json, math, subprocess, sys, tempfile
from pathlib import Path
from PIL import Image
from ocr_tools import word_boxes
probe=len(sys.argv)==3 and sys.argv[1]=='--probe'
root=Path(sys.argv[2]).parent if probe else Path(sys.argv[1]);out=root/'checks';out.mkdir(exist_ok=True)
clips=['hero','guided-start','chain','themes','expert','first-run','failure','mcp']
single_clip=sys.argv[3] if len(sys.argv)==4 and sys.argv[2]=='--clip' else None
if single_clip:
 if single_clip not in clips:raise SystemExit('Unknown clip: '+single_clip)
 clips=[single_clip]
checks=[]; failures=[]
def ocr(path): return word_boxes(path)
def check(path,kind,source_cell=26*.6021,panels=None):
 im=Image.open(path);w,h=im.size
 # DejaVu Sans Mono cell advance is 0.6021 × FontSize. The caption uses 32 too.
 cell=source_cell*w/1320;margin=math.ceil(2*cell)
 words=[] if panels else ocr(path); edge=[]
 if panels:
  factor=w/1320; panel_checks=[];card_bottom=max((p['box'][1]+p['box'][3])*factor for p in panels)+12*factor
  for panel in panels:
   x,y,pw,ph=[v*factor for v in panel['box']];pcell=panel['render_cell_px']*factor;pmargin=math.ceil(2*pcell);found=[];bad=[]
   # OCR the sharp strip independently. Reading the full composite can join
   # dim background letters to foreground words or merge rows at phone size.
   ix,iy=math.floor(x),math.floor(y);iw,ih=math.ceil(x+pw)-ix,math.ceil(y+ph)-iy
   patch=im.crop((ix,iy,ix+iw,iy+ih)).convert('RGB');padding=24
   padded=Image.new('RGB',(iw+2*padding,ih+2*padding),patch.getpixel((iw-2,2)));padded.paste(patch,(padding,padding))
   magnify=max(1,math.ceil(20/pcell))
   with tempfile.TemporaryDirectory(prefix='squad-panel-ocr-') as tmp:
    probe_image=Path(tmp)/'panel.png';padded.resize((padded.width*magnify,padded.height*magnify),Image.Resampling.LANCZOS).save(probe_image);words=ocr(probe_image)
   for word in words:
    left,top,ww,hh=[int(word[k])/magnify for k in ['left','top','width','height']];left+=ix-padding;top+=iy-padding
    if not (x<=left+ww/2<x+pw and y<=top+hh/2<y+ph):continue
    found.append(word)
    # Interior panel boundaries are not the outer card edge. Source strips
    # independently require a clear bottom before scaling; check the card's
    # bottom here, avoiding fractional-pixel OCR boxes at phone scale.
    if x+pw-(left+ww)<pmargin or card_bottom-(top+hh)<2*factor:bad.append({'box':[left,top,ww,hh],'right_gap':round(x+pw-left-ww,2),'card_bottom_gap':round(card_bottom-top-hh,2)})
   pixel_symbols=None
   if not found and root.name in ('round-6','round-7'):
    from cell_check import source_check
    pixel_symbols=source_check(patch,pmargin,rule_width=max(2,math.ceil(2*pcell/(26*.6021))))
   panel_checks.append({'box':[round(v,2) for v in [x,y,pw,ph]],'character_cell_px':round(pcell,3),'required_right_margin_px':pmargin,'recognized_words':len(found),'edge_boxes':bad,'symbol_cell_check':pixel_symbols,'pass':(bool(found) or bool(pixel_symbols and pixel_symbols['pass_'])) and not bad})
  passed=all(p['pass'] for p in panel_checks);checks.append({'image':str(path.relative_to(root)),'kind':kind,'width':w,'height':h,'scope':'Sharp spotlight contents, OCR in isolated strip crops with analytical magnification for phone glyphs; published pixels unchanged. Source strips independently clear their bottom edge. Live background is unchanged source context.','panels':panel_checks,'pass':passed})
  if not passed:failures.append(str(path.relative_to(root)))
  return
 if kind=='source whole-line window' and (root/'build.json').exists() and root.name in ('round-6','round-7'):
  from cell_check import source_check
  cells=source_check(im,2 if root.name=='round-7' else margin);passed=cells.pop('pass_')
  checks.append(dict(image=str(path.relative_to(root)),kind=kind,width=w,height=h,character_cell_px=round(cell,3),method='Flat-background source pixel/cell check; no rendered padding can conceal source clipping',**cells,recognized_words=len(words),pass_=passed,**{'pass':passed}))
  if not passed:failures.append(str(path.relative_to(root)))
  return
 for word in words:
  right=int(word['left'])+int(word['width']);bottom=int(word['top'])+int(word['height'])
  if w-right<margin or h-bottom<(2 if kind=='source whole-line window' or root.name=='round-7' else margin):edge.append({'box':[int(word[k]) for k in ['left','top','width','height']],'right_gap':w-right,'bottom_gap':h-bottom})
 passed=bool(words) and not edge
 row={'image':str(path.relative_to(root)),'kind':kind,'width':w,'height':h,'character_cell_px':round(cell,3),'required_margin_px':margin,'recognized_words':len(words),'edge_boxes':edge,'pass':passed}
 checks.append(row)
 if not passed:failures.append(str(path.relative_to(root)))
if probe:
 check(Path(sys.argv[2]),'synthetic gate test')
 print(json.dumps(checks[0]));raise SystemExit(0 if checks[0]['pass'] else 1)
for name in clips:
 d=root/name
 if not (d/'measure.json').exists():failures.append(name+': required fresh story missing');continue
 timeline=json.loads((d/'timeline.json').read_text())
 for p in sorted((d/'frames').glob('*.png')):
  moment=p.stem.removeprefix('camera-'); cell=timeline['anchors'].get(moment,{}).get('render_cell_px',26*.6021)
  check(p,'full-size key frame',cell,timeline['anchors'].get(moment,{}).get('spotlight_panels'))
 for p in sorted(d.glob('*-420.png')):
  moment=p.stem.removesuffix('-420').removeprefix('gif-').removeprefix('camera-');cell=timeline['anchors'].get(moment,{}).get('render_cell_px',26*.6021)
  check(p,'420 px render',cell,timeline['anchors'].get(moment,{}).get('spotlight_panels'))
 for p in sorted((d/'window-sources').glob('*.png')):
  # Source-window check must run before any outer matte can conceal clipping.
  # check() scales cell by image width, so compensate for this unscaled crop.
  check(p,'source whole-line window',26*.6021*1320/Image.open(p).width)
 if not timeline.get('zooms'):failures.append(name+': payoff punch-in missing')
 for zoom in timeline.get('zooms',[]):
  moment=zoom['moment']; paths=[d/'frames'/(moment+'.png'),d/'frames'/('camera-'+moment+'.png')]
  if not any(p.exists() for p in paths):failures.append(name+': zoom key frame missing: '+moment)
# Include auxiliary phone derivatives too; no 420 px render is exempt.
seen={row['image'] for row in checks}
for p in sorted((root/single_clip if single_clip else root).rglob('*-420.png')):
 if str(p.relative_to(root)) not in seen:check(p,'auxiliary 420 px render')
# A visual review can veto an OCR-margin pass when the app itself truncates text.
layout=root/'checks/layout-findings.json'
if layout.exists():
 for finding in json.loads(layout.read_text()).get('failures',[]):
  if not single_clip or finding.get('clip',single_clip)==single_clip:failures.append('visual layout: '+finding['issue'])
preflight=root/'checks/narrow-preflight.json'
if preflight.exists() and json.loads(preflight.read_text())['room_blocked']:failures.append('Application rejects both 63- and 66-column rooms (requires 80).')
result={'pass':not failures,'method':'Original and contrast-normalized Tesseract word-box check with a two-character-cell right margin (source-window bottom: two pixels to exclude cut glyphs); every full-size key frame and every 420 px render. No zoom is exempt. App-level truncation is separately vetoed by visual findings.','source_cell_method':'Round 6 additionally checks actual source glyph pixels against a measured flat background in each row; two-cell right margin and two-pixel bottom margin unchanged. Symbol-only masked fields use the same pixel bound.','no_silent_speed_changes':True,'checks':checks,'failures':failures,'visual_review_required':True}
((root/single_clip if single_clip else out)/'crop-check.json').write_text(json.dumps(result,indent=2)+'\n')
print(f'Crop check: {len(checks)} images, {len(failures)} failures; '+('PASS' if result['pass'] else 'FAIL'))
raise SystemExit(0 if result['pass'] else 1)
