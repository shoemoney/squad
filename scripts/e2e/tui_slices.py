"""Independent slice ownership, mappings and executable registration contracts."""
import importlib.util
import json
from pathlib import Path

SLICES = ('a', 'b', 'c', 'd')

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
    for path in sorted(Path(directory).glob('slice_*.json')):
        data = json.loads(path.read_text())
        owner = data.get('slice')
        if data.get('schema') != 1 or owner not in SLICES or path.name != 'slice_'+owner+'.json':
            raise ValueError('Invalid slice mapping header: '+str(path))
        for identifier, journey in data['mappings'].items():
            if identifier in seen or identifier not in rows or not owns(owner, identifier):
                raise ValueError('Unknown, duplicate or foreign slice row: '+identifier)
            if not isinstance(journey, str) or not journey.startswith('slice-'+owner+':'):
                raise ValueError('Mapping must name its slice journey: '+identifier)
            seen.add(identifier)
            rows[identifier]['test'] = journey

def registrations(directory):
    """Yield (slice, name, callable, options) from module register(add)."""
    registered = []
    for owner in SLICES:
        path = Path(directory)/('tui_slice_'+owner+'.py')
        if not path.exists():
            continue
        spec = importlib.util.spec_from_file_location('tui_slice_'+owner, path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        def add(name, fn, *, scenario='happy', extra=None, setup=False,
                fast=False, sizes=((80,24),(120,36)), defect=None, _owner=owner):
            key = 'slice-'+_owner+':'+name
            if not name or not callable(fn) or any(row[1] == key for row in registered):
                raise ValueError('Invalid or duplicate journey: '+key)
            registered.append((_owner,key,fn,dict(scenario=scenario,extra=extra,
                setup=setup,fast=fast,sizes=tuple(sizes),defect=defect)))
        module.register(add)
    return registered
