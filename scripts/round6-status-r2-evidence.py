#!/usr/bin/env python3
"""Offline round-two evidence using the original isolated native-terminal harness."""
import importlib.util, tempfile
from pathlib import Path
spec=importlib.util.spec_from_file_location('e','scripts/onramp-evidence.py');e=importlib.util.module_from_spec(spec);spec.loader.exec_module(e)
out=Path('docs/reports/round6-status-r2').resolve()
with tempfile.TemporaryDirectory(prefix='round6-r2-evidence-') as temp:
 c=e.Capture(out,Path(temp))
 try:
  for size in ('80x24','140x42'):
   c.bootstrap(size,'dark');c.send('Escape');c.provider.mode='slow-votes'
   c.send(literal='@ernie @super @ultra $tournament Compare designs @peers');c.send('Enter')
   c.wait(lambda t:'Voting:' in t and '/ 2 min' in t,timeout=80);c.shot('voting',stable=False)
   c.send('F7');c.wait(lambda t:'PgUp/PgDn Home/End' in t,stable=True);c.shot('details-top');c.send('End');c.wait(lambda t:'Esc: close' in t,stable=True);c.shot('details-end')
   for cause in ('401','504','drop'):
    c.bootstrap(size,'dark');c.send('Escape');c.provider.mode='cause-'+cause
    c.send(literal='@ernie @super @ultra $tournament Compare designs @peers');c.send('Enter')
    c.wait(lambda t:'Now what?' in t,timeout=100,stable=True);c.shot('cause-'+cause)
   c.bootstrap(size,'mono');c.send('Escape');c.shot('mono-quiet')
 finally:
  c.flush();c.close()
