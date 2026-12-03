"""Code-derived TUI inventory and deliberately conservative staleness gate.

Regenerate after reviewing a source change: python3 scripts/e2e/tui_inventory.py
--write. The source lock covers every TUI module, including newly added files;
changing a handler without revisiting its inventory cannot silently pass CI.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re

ROOT=Path(__file__).resolve().parents[2]
DOC=ROOT/'docs/e2e/features-tui.md'
LOCK=ROOT/'docs/e2e/tui-source-lock.json'

def source(path): return (ROOT/path).read_text()
def slug(value): return re.sub(r'[^a-z0-9]+','-',value.lower()).strip('-')
def inventory():
    rows={}
    def add(identifier, description, path, offset=0, test='GAP'):
        identifier='tui-'+identifier
        line=source(path)[:offset].count('\n')+1
        rows[identifier]=dict(id=identifier,feature=description,source=f'{path}:{line}',test=test)
    path='crates/squad-tui/src/typeahead.rs'; text=source(path)
    modes=[]
    for match in re.finditer(r'"\$([a-z_]+)"',text.split('/// Stable sorting')[0]):
        mode=match[1]
        if mode=='why_it_fails':
            add('mode-alias-why-it-fails','Negative Nancy alias',path,match.start()); continue
        modes.append(mode)
        for phase in ('input','running','pause','result','failure','reader','save','resume'):
            test='mode:'+mode if phase in ('input','result','reader','save','resume') else 'GAP'
            add('mode-'+mode+'-'+phase, f'{mode}: {phase}',path,match.start(),test)
    # Canonical state telemetry plus all help contexts: both detect additions.
    path='crates/squad-tui/src/review_state.rs'; text=source(path)
    for match in re.finditer(r'"([a-z_]+\.[a-z_]+)"',text):
        add('state-'+slug(match[1]),match[1],path,match.start())
    for pathobj in sorted((ROOT/'crates/squad-tui/src/help/content').glob('*.rs')):
        path=str(pathobj.relative_to(ROOT)); text=pathobj.read_text()
        for match in re.finditer(r'id:\s*"([^"]+)"',text):
            add('help-'+slug(match[1]),'Help topic '+match[1]+' opens and returns to origin',path,match.start())
        # Every explicitly documented key per topic, not only global bindings.
        for block in re.finditer(r'pub static (\w+): HelpTopic = HelpTopic \{(.*?)(?=\npub static|\Z)',text,re.S):
            body=block[2]; keys=body.split('keys:',1)[-1].split('commands:',1)[0]
            for index, key in enumerate(re.finditer(r'\(\s*"([^"]+)"\s*,\s*"([^"]+)"',keys)):
                add('hint-'+slug(block[1])+'-'+str(index)+'-'+slug(key[1]),key[1]+': '+key[2],path,block.start())
    path='crates/squad-tui/src/help/bindings.rs'; text=source(path)
    for index,match in enumerate(re.finditer(r'(?:b!\(\s*|key:\s*)"([^"]+)"',text)):
        add('binding-'+str(index)+'-'+slug(match[1]),'Canonical binding '+match[1],path,match.start())
    for path,start,end in [('crates/squad-protocol/src/parser/parser.rs','pub const SLASH_COMMANDS','#[allow'),('crates/squad-tui/src/typeahead.rs','pub const LOCAL_COMMANDS','pub fn describe')]:
        text=source(path); offset=text.index(start); block=text[offset:].split(end)[0]
        for match in re.finditer(r'"(/\w+)"',block):
            add('slash-'+match[1][1:],match[1]+' dispatched inside app',path,offset+match.start())
    path='crates/squad-tui/src/theme/builtins.rs'; text=source(path)
    for name in ['dark','light','mono']+re.findall(r'^\s*\(\s*"([a-z0-9-]+)"',text,re.M):
        add('theme-'+name,'Apply '+name+' and render screen',path,text.find('"'+name+'"'), 'themes')
    path='crates/squad-tui/src/now_what.rs'; text=source(path)
    block=text.split('pub enum Action {')[1].split('}')[0]
    for name in re.findall(r'^\s*(\w+),',block,re.M):
        add('result-action-'+slug(name),'Result/recovery action '+name,path,text.index('    '+name+','))
    path='crates/squad-tui/src/palette.rs'; text=source(path)
    for match in re.finditer(r'^\s*(\w+)(?:\([^\n]+\))?,',text.split('pub enum Effect {')[-1].split('}')[0],re.M):
        add('palette-'+slug(match[1]),'Palette effect '+match[1],path)
    for identifier,description,path,test in [
        ('session-list','List saved sessions','session_picker.rs','navigation'),
        ('session-switch','Switch sessions preserving draft','session_picker.rs','GAP'),
        ('session-rename','MISSING PRODUCT FEATURE: no TUI rename control','session_picker.rs','GAP'),
        ('session-delete','MISSING PRODUCT FEATURE: no TUI delete control','session_picker.rs','GAP'),
        ('size-guard','Resize below 80x24, recover to same state','layout.rs','navigation'),
        ('no-color','NO_COLOR renders without colour SGR','fx/caps.rs','no-color'),
        ('guided-expert','Ctrl+G persists expert/guided preference','guided.rs','navigation'),
        ('chain-free','Enter-only free chain through saved PRD and reader','plan_chain.rs','GAP'),
        ('chain-small-context','Enter-only paid small-context chain recovers','followup_recovery.rs','GAP'),
        ('chain-prd-budget','Enter-only paid chain with insufficient PRD budget recovers','followup_recovery.rs','GAP'),
        ('cancel-mid-run','Cancel active work and complete retry','now_what.rs','GAP'),
    ]: add(identifier,description,'crates/squad-tui/src/'+path,0,test)
    return sorted(rows.values(),key=lambda r:r['id'])

def lock():
    paths=list((ROOT/'crates/squad-tui/src').rglob('*.rs'))
    paths += [ROOT/p for p in ['crates/squad-protocol/src/parser/parser.rs','crates/squad-cli/src/wizard.rs','crates/squad-cli/src/setup.rs'] if (ROOT/p).exists()]
    return {str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}

def document(rows):
    gaps=sum(r['test']=='GAP' for r in rows)
    lines=['# Terminal UI end-to-end inventory','',
        '## Open release requirements','',
        '- Session rename and delete have no interactive implementation in `session_picker.rs`.',
        '- GAP means no asserted executable journey is currently mapped. It is a release failure, never a pass.',
        '- A test mapping names an executable assertion, not evidence that the current candidate passed it. See runner `results.json` for execution status.',
        '- Existing PTY help/chain coverage: `crates/squad-cli/tests/pty.rs:2336`, `:2529`, `:2592`; `crates/squad-cli/tests/support/guided_pty.rs:134`, `:330`, `:426`. These run in the workspace gate; they do not prove an arbitrary supplied binary.',
        '',f'{len(rows)} feature rows; {len(rows)-gaps} mapped to candidate journeys; {gaps} GAP rows.','',
        'Run `scripts/e2e/run-tui.sh BINARY`; `--fast` selects smoke journeys. Full mode journeys are long (both 80x24 and 120x36). The fixture executable must be next to BINARY at `examples/mock_openrouter`. Evidence lives outside Git; every feature receives PASS, FAIL, GAP or NOT_RUN in JSON. Full release mode exits nonzero with GAP/NOT_RUN.',
        '', 'Staleness: `cargo test -p squad-tui --test e2e_inventory` checks this table against code and the source lock. The lock deliberately also flags changed handlers, unregistered keys, and new Rust modules. Review changes, then run `python3 scripts/e2e/tui_inventory.py --write`.',
        '', '| Feature ID | Behavior | Code | Candidate journey |','|---|---|---|---|']
    for r in rows:
        lines.append('| '+ ' | '.join(str(r[k]).replace('|','/').replace('\n',' ') for k in ('id','feature','source','test'))+' |')
    return '\n'.join(lines)+'\n'

def main():
    parser=argparse.ArgumentParser(); parser.add_argument('--write',action='store_true');parser.add_argument('--check',action='store_true');args=parser.parse_args()
    rows=inventory(); expected=document(rows); expected_lock=json.dumps(lock(),indent=2)+'\n'
    if args.write:
        DOC.parent.mkdir(exist_ok=True);DOC.write_text(expected);LOCK.write_text(expected_lock)
    elif not DOC.exists() or DOC.read_text()!=expected or not LOCK.exists() or LOCK.read_text()!=expected_lock:
        parser.exit(1,'TUI inventory is stale. Review interactive changes and regenerate with --write.\n')
    print(f'TUI inventory: {len(rows)} rows; {sum(r["test"]=="GAP" for r in rows)} gaps')
if __name__=='__main__': main()
