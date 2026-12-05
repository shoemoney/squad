"""An isolated live snapshot can lag; never refund already observed requests."""
from pathlib import Path
import json,time,subprocess
root=Path(__file__).resolve().parent
result=json.loads((root/'accounting-high-water.json').read_text()) if (root/'accounting-high-water.json').exists() else {'max_model_requests':0,'max_HTTP_upper':0,'decreases':[]}
while True:
    try:row=json.loads((root/'accounting.json').read_text())
    except (FileNotFoundError,json.JSONDecodeError):time.sleep(.1);continue
    # Earlier receipt bound used every5s. Main source applies exponential
    # backoff: first pending tick, then >=10,20,40,... seconds (cap300).
    # Keep immediate/boundary/shutdown3 slots and never reduce observed sends.
    old_receipts=row['receipt_GET_upper'];tight=0
    for db in row['databases']:
        for receipt in db['delayed_receipts']:
            seconds=max(0,receipt['upper']-3)*5;due=0;tries=0;ticks=0
            while due<=seconds:
                ticks+=1;tries+=1;due+=min(5*(2**min(tries,16)),300)
            tight+=min(receipt['upper'],ticks+3)
    row['provider_HTTP_upper']-=old_receipts-tight
    row['provider_HTTP_upper']+=24  # old-binary metadata+16; judge repair+8
    result['receipt_GET_upper_backoff']=tight
    result['judge_repair_metadata_upper']=8
    for key,field in [('max_model_requests','provider_model_requests'),('max_HTTP_upper','provider_HTTP_upper')]:
        if row[field]<result[key]:
            event={'utc':time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()),'field':field,'observed':row[field],'retained':result[key]}
            if not result['decreases'] or result['decreases'][-1]['observed']!=event['observed']:result['decreases'].append(event)
        result[key]=max(result[key],row[field])
    (root/'accounting-high-water.json').write_text(json.dumps(result,indent=2))
    if result['max_HTTP_upper']>=185:
        subprocess.run(['tmux','-L','squad-first-run-main','send-keys','-t','run','C-c'])
        (root/'high-water-guard-stop.json').write_text(json.dumps(result,indent=2));break
    if (root/'live-finished.json').exists():break
    time.sleep(.5)
