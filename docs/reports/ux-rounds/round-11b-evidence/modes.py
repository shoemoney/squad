import subprocess as sp,sys,time,json
from pathlib import Path
R=Path(__file__).parent
C=R/'control.py'
def run(*a):
 r=sp.run([sys.executable,str(C),*a],capture_output=True,text=True)
 if r.returncode:raise RuntimeError(r.stderr)
 return r.stdout
modes={
'survey':'@all $survey Why test software?',
'forecast':'@all $forecast Will the project launch by 2027-12-31?',
'forge':'@all $forge Write a concise announcement -- Keep it direct',
'decide':'@all $decide Choose a database',
'negotiate':'@all $negotiate Reliable delivery -- Supplier needs cash',
'probe':'@all $probe Intermittent noise, fan ruled out, inspect indicator only',
'crosscheck':'@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff.',
'blow_it_up':'@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse',
'negative_nancy':'@all $negative_nancy --rounds 3 All requests are accepted without authentication.',
'rank':'@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons',
'trace':'@all $trace Retention\n--\nRecords are retained for thirty days.',
'tune':'$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers',
'grill':'@all $grill Build a database service',
'census':'@all $census Build a database service',
'readback':'@all $readback The service retains records. The operator deletes backups. The client retries requests.',
'debug':'@all $debug DNS resolution fails',
'bass_ackwards_prd':'@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts',
'tournament':'@all $tournament Propose a service',
}
for i,name in enumerate(sys.argv[1:]):
 theme='dark';size=('120','36')
 print(run('new','mode-'+name,*size,theme,'fixture'),flush=True)
 run('paste',modes[name]);run('keys','Enter');time.sleep(1)
 print(run('cap','02-outcome'),flush=True)
 run('keys','F1');print(run('cap','03-help'),flush=True);run('keys','F1')
 # Human pauses are left for independent follow-up; completed menus accept v.
 print(run('keys','v'),flush=True);print(run('cap','04-reader-or-state'),flush=True)
 run('close')
