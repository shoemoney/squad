"""Independent slice ownership, mappings and executable registration contracts."""
import importlib.util
import json
import inspect
import re
import sys
from pathlib import Path

SLICES = ('a', 'b', 'c', 'd')

def journey_names(test):
    return test.split(', ') if test.startswith('slice-') else ()


def legacy_journey_name(journey):
    return re.sub(r'-\(\d+, \d+\)$', '', journey)


def matches_journey(test, journey):
    return legacy_journey_name(journey) in journey_names(test)


def owns(slice_id, feature_id):
    if slice_id in ('a', 'b'):
        if not feature_id.startswith('tui-hint-'):
            return False
        first = feature_id[len('tui-hint-'):][:1]
        return ('a' <= first <= 'm') if slice_id == 'a' else ('n' <= first <= 'z')
    if slice_id == 'c':
        return feature_id.startswith(('tui-help-', 'tui-binding-'))
    return feature_id.startswith(tuple('tui-'+p+'-' for p in
        ('mode', 'result', 'recovery', 'overlay', 'palette', 'chain', 'state')))

def apply_mappings(rows, directory):
    seen = set()
    paths=[*Path(directory).glob('slice_*.json'),*Path(directory).parent.glob('tui_slice_?.json')]
    for path in sorted(paths):
        data=json.loads(path.read_text())
        if path.name.startswith('tui_slice_'):
            owner=path.stem[-1]; mappings=data
        else:
            owner=data.get('slice');mappings=data.get('mappings',{})
            if data.get('schema')!=1 or path.name!='slice_'+str(owner)+'.json':
                raise ValueError('Invalid slice mapping header: '+str(path))
        if owner not in SLICES:raise ValueError('Unknown slice '+str(owner))
        for identifier, journey in mappings.items():
            if journey=='GAP':continue
            if identifier in seen or identifier not in rows or not owns(owner, identifier):
                raise ValueError('Unknown, duplicate or foreign slice row: '+identifier)
            if isinstance(journey,str) and journey.startswith(('reference:','not-feature:','gap:')):
                rows[identifier]['test']='GAP';rows[identifier]['gap_reason']=journey
                seen.add(identifier)
                continue
            names = journey if isinstance(journey, list) else [journey]
            if not names or any(not isinstance(name, str) or not name.startswith(
                tuple('slice-'+part+sep for part in SLICES for sep in (':','-'))
            ) for name in names):
                raise ValueError('Mapping must name registered slice journeys: '+identifier)
            names = [name.replace('slice-'+owner+'-', 'slice-'+owner+':', 1)
                     if name.startswith('slice-'+owner+'-') else name for name in names]
            if len(names) != len(set(names)):
                raise ValueError('Duplicate journey for feature: '+identifier)
            seen.add(identifier)
            rows[identifier]['test'] = ', '.join(names)


def registrations(directory):
    """Yield (slice, name, callable, options) from module register(add)."""
    registered = []
    for owner in SLICES:
        path = Path(directory)/('tui_slice_'+owner+'.py')
        if not path.exists():
            continue
        spec = importlib.util.spec_from_file_location('tui_slice_'+owner, path)
        module = importlib.util.module_from_spec(spec)
        sys.modules[spec.name]=module
        spec.loader.exec_module(module)
        if len(inspect.signature(module.register).parameters)!=1:continue
        def add(name, fn, *, scenario='happy', extra=None, setup=False,
                fast=False, sizes=((80,24),(120,36)), defect=None, _owner=owner):
            key = 'slice-'+_owner+':'+name
            if not name or not callable(fn) or any(row[1] == key for row in registered):
                raise ValueError('Invalid or duplicate journey: '+key)
            registered.append((_owner,key,fn,dict(scenario=scenario,extra=extra,
                setup=setup,fast=fast,sizes=tuple(sizes),defect=defect)))
        module.register(add)
    return registered


def legacy_jobs(directory, kit_case, binary, output, sizes):
    """Keep worker-owned cleanup wrappers while scheduling their cases together."""
    jobs=[]
    def collect(name, ids, fn, defect=None):
        name=re.sub(r'^slice-([abc])-',r'slice-\1:',name)
        jobs.append((name,ids,fn,defect))
    for owner in SLICES:
        module=sys.modules.get('tui_slice_'+owner)
        if module is None:continue
        params=list(inspect.signature(module.register).parameters)
        if len(params)==3:module.register(collect,kit_case,sizes)
        elif len(params)==4:module.register(collect,binary,output,sizes)
    return jobs
