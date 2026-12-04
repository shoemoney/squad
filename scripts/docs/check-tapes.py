#!/usr/bin/env python3
"""Statically validate the 1.0 VHS recipes against the current source, without recording."""
import argparse
import ast
import json
from pathlib import Path
import re
import subprocess
import tempfile
import os
ROOT=Path(__file__).resolve().parents[2]
MEDIA=ROOT/'docs/media/v1.0.0'
SCREENS={
 'Build a plan':'crates/squad-tui/src/guided.rs',
 'Now what\\?':'crates/squad-tui/src/now_what.rs',
 'Run this step':'crates/squad-tui/src/now_what.rs',
 'Whole guided path':'crates/squad-tui/src/guided_chain_review.rs',
 'Your OpenRouter key':'crates/squad-tui/src/wizard.rs',
 '2 of 3':'crates/squad-tui/src/wizard.rs',
 'Choose models':'crates/squad-tui/src/wizard.rs',
 'PRD saved:':'crates/squad-tui/src/now_what.rs',
 'ELIMINATED':'crates/squad-tui/src/widgets/tournament.rs',
 'Blow it up tested the plan':'crates/squad-tui/src/now_what.rs',
 'Likely':'crates/squad-tui/src/app.rs',
 'READ IT BACK':'crates/squad-tui/src/widgets/readback.rs',
}
KEYS={
 'Enter':'crates/squad-tui/src/guided.rs',
 'Escape':'crates/squad-tui/src/guided.rs',
 'Down':'crates/squad-tui/src/help/bindings.rs',
 'PageDown':'crates/squad-tui/src/help/bindings.rs',
 'Ctrl+C':'crates/squad-tui/src/help/bindings.rs',
 'Ctrl+L':'docs/media/v1.0.0/reader-driver.py',
 'Ctrl+T':'docs/media/v1.0.0/reader-driver.py',
 'Ctrl+O':'docs/media/v1.0.0/reader-driver.py',
}
DIRECTIVES={'Output','Set','Hide','Show','Sleep','Screenshot','Env'}
def main():
 ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--output',type=Path);ap.add_argument('--binary',type=Path);args=ap.parse_args()
 errors=[];rows=[]
 if args.binary:
  with tempfile.TemporaryDirectory(prefix='squad-tape-help-') as home:
   for command in ([],['doctor'],['modes'],['mcp']):
    help_text=subprocess.check_output([str(args.binary.resolve()),*command,'--help'],cwd=home,env={'PATH':os.defpath,'HOME':home,'TERM':'dumb'},text=True)
    if not command:
     for flag in ('--version','--env-file','--data-dir'):
      if flag not in help_text:errors.append('missing CLI flag '+flag)
 for p in sorted((MEDIA/'tapes').glob('*.tape')):
  evidence=[];driver='reader-driver.py' in p.read_text()
  for n,line in enumerate(p.read_text().splitlines(),1):
   l=line.strip()
   if not l or l.startswith('#'):continue
   head=l.split()[0]
   if head in DIRECTIVES:continue
   if head.startswith('Wait+Screen@'):
    match=re.fullmatch(r'Wait\+Screen@\d+s /(.+)/',l)
    screen=match[1] if match else None;source=SCREENS.get(screen)
    if not source or screen.replace('\\?','?') not in (ROOT/source).read_text():errors.append(f'{p.name}:{n}: unmatched screen {screen}')
    evidence.append({'line':n,'kind':'wait','value':screen,'source':source});continue
   if head.startswith('Type'):
    value=l[len(head):].strip()
    if len(value)<2 or value[0] not in ('"','`') or value[-1]!=value[0]:errors.append(f'{p.name}:{n}: malformed Type');continue
    value=value[1:-1]
    sources=[]
    if 'source docs/' in value:
     sources=['docs/media/v1.0.0/fixture-shell.sh','crates/squad-cli/examples/mock_openrouter.rs','crates/squad-agents/tests/support/offline/mod.rs']
     scenario=re.search(r'fixture-shell.sh ([a-z0-9-]+)',value)[1]
     if ('"'+scenario+'"') not in (ROOT/sources[-1]).read_text():errors.append(f'{p.name}:{n}: missing fixture scenario {scenario}')
    elif value.startswith('squad'):
     sources=['crates/squad-cli/src/args.rs']
    elif 'reader-driver.py' in value or 'save-failover.py' in value or 'mcp-demo.py' in value:
     sources=['docs/media/v1.0.0/'+re.search(r'([a-z-]+\.py)',value)[1]]
    elif value.startswith('cp '):sources=['crates/squad-tui/src/now_what.rs']
    elif '$tournament' in value or '$readback' in value or value=='1a 2a 3a':sources=['crates/squad-protocol/src/parser/parser.rs']
    elif value in ('/sessions','/theme'):sources=['crates/squad-tui/src/app.rs','crates/squad-protocol/src/parser/parser.rs']
    elif value in ('b','p','v'):sources=['crates/squad-tui/src/now_what.rs']
    elif value=='g':sources=['crates/squad-tui/src/widgets/help.rs']
    elif value=='f' or value=='fixture-key':sources=['crates/squad-cli/src/wizard.rs']
    elif value=='Save a job safely after a worker crash':sources=['crates/squad-tui/src/guided.rs']
    else:errors.append(f'{p.name}:{n}: unclassified Type')
    for s in sources:
     if not (ROOT/s).exists():errors.append(f'{p.name}:{n}: missing source {s}')
    # No synthetic key value or hidden shell preparation is copied into the report.
    evidence.append({'line':n,'kind':'type','source':sources});continue
   if l not in KEYS:errors.append(f'{p.name}:{n}: unsupported key/directive {l}')
   elif l in ('Ctrl+L','Ctrl+T','Ctrl+O') and not driver:errors.append(f'{p.name}:{n}: function-key bridge required')
   evidence.append({'line':n,'kind':'key','value':l,'source':KEYS.get(l)})
  rows.append({'tape':p.stem,'bridge':driver,'evidence':evidence})
 for p in MEDIA.glob('*.py'):ast.parse(p.read_text(),filename=str(p))
 subprocess.run(['bash','-n',str(MEDIA/'fixture-shell.sh')],check=True)
 report={'tapes':rows,'errors':errors,'scope':'Static parse and source anchors only; no VHS/PTY execution, recording or provider calls.'}
 if args.output:args.output.write_text(json.dumps(report,indent=2)+'\n')
 print(f'{len(rows)} tapes; {sum(len(r["evidence"]) for r in rows)} command/key/screen checks; {len(errors)} errors')
 for e in errors:print(e)
 raise SystemExit(bool(errors))
if __name__=='__main__':main()
