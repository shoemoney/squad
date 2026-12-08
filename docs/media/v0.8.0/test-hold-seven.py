#!/usr/bin/python3
"""Boundary tests for the two-sided round-seven pacing budget."""
import importlib.util,json,sys
from pathlib import Path
p=Path(__file__).with_name('hold-check-seven.py');spec=importlib.util.spec_from_file_location('gate',p);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
cases=[]
for words,seconds,opaque,expected in [(0,2.5,True,True),(7,2.5,True,True),(8,2.6,True,False),(8,2.7,True,True),(8,3.7,True,False),(35,11.7,True,True),(36,12,True,False),(9,3,False,False),(15,5,True,True),(15,6,True,True),(15,6.1,True,False)]:
 r=m.bounds(words,seconds,opaque);assert r['pass_']==expected,r;cases.append(dict(**r,expected=expected))
for begin,duration,prior,expected in [(5.9,10,10,True),(6,10,10,False),(5,10.1,10,False)]:
 assert m.timing_bounds(begin,duration,prior)==expected
 cases.append(dict(payoff_begins=begin,duration=duration,prior_duration=prior,expected=expected))
root=Path(sys.argv[1]);(root/'checks').mkdir(exist_ok=True);(root/'checks/word-hold-self-test.json').write_text(json.dumps(dict(pass_=True,cases=cases),indent=2)+'\n');print('Fourteen reading-budget and payoff boundary tests passed')
