"""Collect a full run and explicit corrections without losing failed attempts."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
from tui_manifest import suite_manifest, verify_suite, validate_run, feature_results


def collect(paths):
    if not paths:
        raise ValueError('Supply a full result followed by any corrections')
    runs=[json.loads(path.read_text()) for path in paths]
    reference=runs[0]['manifest']
    current=suite_manifest()
    registry=current['feature_registry']
    mappings=None
    for run in runs:
        verify_suite(run['manifest'], current)
        if run['manifest']['fast']:
            raise ValueError('Fast runs cannot replace release evidence')
        for key in ('binary_sha256','provider_sha256','pty_harness_sha256',
                    'driver_sha256','inventory_sha256','installed','review_state_compiled',
                    'candidate_source'):
            if key not in run['manifest'] or run['manifest'][key]!=reference[key]:
                raise ValueError('Different frozen executable or runner: '+key)
        observed=validate_run(run, registry, mappings)
        if mappings is None:
            if any(f['status']=='NOT_RUN' for f in run['features']):
                raise ValueError('The first result must be a complete run')
            mappings=observed
    latest={};history=[]
    for index,run in enumerate(runs):
        for journey in run['journeys']:
            attempt=dict(journey,verification=index)
            latest[journey['journey']]=attempt
            history.append(attempt)
    features=feature_results(reference['feature_registry'], list(latest.values()))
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
