"""Closed producer inventory and byte-level privacy checks for PTY tests."""
import re

SENTINELS={'question':'zQ7vN2xK8mP4','session':'yR9wL3aB6cD5','search':'xS8kJ4fH2gV7','path':'/q7R2/wT6nM9pQ3rZ1','key':'sk-vU5bC7dE8fG2'}

def required_screens(root):
    text=(root/'crates/squad-tui/src/review_state.rs').read_text().split('fn closed_mode',1)[0]
    required=set(re.findall(r'"([a-z_]+\.[a-z_]+)"',text))|{'palette','surface:help','surface:search','surface:cancellation'}
    for relative in ('wizard.rs','wizard/setup_destination.rs','wizard/unavailable.rs'):
        text=(root/'crates/squad-cli/src'/relative).read_text()
        required.update(re.findall(r'review_state::(?:observe_setup|setup)\(\s*"([^"]+)"',text))
    return required

def scan(paths):
    for path in paths:
        data=path.read_bytes()
        for kind,text in SENTINELS.items():
            for i in range(len(text)-5):
                if text[i:i+6].encode() in data:raise AssertionError('private six-character '+kind+' fragment in '+path.name)

def matches(state,target):
    return (state.get('surface')==target[8:] if target.startswith('surface:') else state.get('id')==target)

