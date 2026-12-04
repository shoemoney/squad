"""Collect a full run and explicit corrections without losing failed attempts."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import tui_inventory


def collect(paths):
    runs=[json.loads(path.read_text()) for path in paths]
    reference=runs[0]['manifest']
    for run in runs:
        if run['manifest']['fast']:
            raise ValueError('Fast runs cannot replace release evidence')
        for key in ('binary_sha256','provider_sha256','pty_harness_sha256'):
            if run['manifest'][key]!=reference[key]:
                raise ValueError('Different frozen executable: '+key)
    if any(f['status']=='NOT_RUN' for f in runs[0]['features']):
        raise ValueError('The first result must be a complete run')
    latest={};history=[]
    for index,run in enumerate(runs):
        for journey in run['journeys']:
            attempt=dict(journey,verification=index)
            latest[journey['journey']]=attempt
            history.append(attempt)
    features=[]
    for feature in tui_inventory.inventory():
        evidence=[j for j in latest.values() if feature['id'] in j['feature_ids']]
        statuses={j['status'] for j in evidence}
        if feature['test']=='GAP':status='GAP'
        elif not statuses:status='NOT_RUN'
        elif statuses=={'PASS'}:status='PASS'
        elif statuses <= {'PASS','XFAIL'}:status='XFAIL'
        else:status='FAIL'
        features.append(dict(feature,status=status,journeys=[j['journey'] for j in evidence]))
    verifications=[dict(path=str(path.resolve()),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
        manifest=run['manifest'],seconds=run['seconds']) for path,run in zip(paths,runs)]
    return dict(manifest=reference,verifications=verifications,
        collector_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        seconds=round(sum(r['seconds'] for r in runs),3),full_run_seconds=runs[0]['seconds'],
        features=features,journeys=list(latest.values()),attempt_history=history)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('results',type=Path,nargs='+')
    args=parser.parse_args()
    result=collect(args.results)
    args.output.write_text(json.dumps(result,indent=2)+'\n')
    print('FEATURE ID | STATUS')
    for feature in result['features']:print(feature['id']+' | '+feature['status'])
    print(dict(Counter(f['status'] for f in result['features'])))
    print('Covered wall time including corrections:',result['seconds'])
    return int(any(f['status']!='PASS' for f in result['features']))


if __name__=='__main__':
    raise SystemExit(main())
