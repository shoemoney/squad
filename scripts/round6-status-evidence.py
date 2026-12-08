#!/usr/bin/env python3
"""Focused round-6 captures using the existing isolated on-ramp harness. Run from repo root."""
import importlib.util, tempfile, json, re
from pathlib import Path
spec=importlib.util.spec_from_file_location('e', 'scripts/onramp-evidence.py'); e=importlib.util.module_from_spec(spec);spec.loader.exec_module(e)
out=Path('docs/reports/round6-status').resolve()
with tempfile.TemporaryDirectory(prefix='round6-evidence-') as temp:
 c=e.Capture(out,Path(temp))
 try:
  for size in ('80x24','140x42'):
   c.bootstrap(size,'dark');c.send('Escape');c.provider.mode='contest-forfeit'
   c.send(literal='@ernie @super @ultra $tournament Compare designs @peers');c.send('Enter')
   c.wait(lambda t:'this attempt' in t,timeout=40);c.shot('attempt-clock',stable=False)
   c.send('F7');c.shot('status-details',stable=False);c.send('Escape')
   for theme in ('dark','mono'):
    c.provider.mode='paid';c.launch(size,theme);c.key_step();c.submit(paid=True);c.picker()
    e.untick_all(c);e.tick_rows(c,[9,10,11]);c.send('Enter');c.room();c.send('Escape')
    state=c.state;c.stop_window()
    with (state/'settings.conf').open('a') as f:f.write('\nSQUAD_DEBATE_CONFIRM_USD=0\n')
    c.launch(size,theme,state=state,flags=['-r']);c.room();c.send('Escape')
    c.send(literal='@all $tournament Compare designs @peers');c.send('Enter')
    c.wait(lambda t:'[N Cancel]' in t,timeout=40);c.shot('paid-confirmation')
    c.send('Enter');c.shot('cancelled-confirmation')
 finally:
  c.flush();c.close()
