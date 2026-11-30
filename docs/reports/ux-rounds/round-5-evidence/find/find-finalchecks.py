exec(open('/tmp/find-extras.py').read().rsplit('\nif __name__',1)[0])
def topic(t,n):
 keys('F1');keys('/');text(t);keys('Enter');cap(n);keys('PgDn');cap(n+'-bottom');keys('Escape')
fresh();size(140,42)
for t,n in [('commands','commands-confirmed'),('export','export-confirmed'),('keyboard','keyboard-confirmed'),('settings','settings-confirmed'),('participants','participants-confirmed')]:topic(t,n)
cmd('@all $survey Why test software?',3);cmd('/export survey',.3);cap('export-survey-path');keys('F1');cap('export-survey-help');keys('Escape');keys('Enter');time.sleep(.5);cap('export-survey-success');keys('Escape')
fresh('slow','0');cmd('@all $forecast Will the project launch by 2027-12-31?',.2);cap('preflight');keys('F1');cap('preflight-help');shot('preflight-help');keys('Escape');keys('Enter');time.sleep(.4);keys('F1');cap('streaming-help');keys('Escape');keys('Escape');cap('stop-armed');keys('Escape');time.sleep(.5);cap('stopped');keys('F1');cap('stopped-help');keys('Escape')
fresh();cmd('@all $readback The service retains records. The operator deletes backups. The client retries requests.',3);cap('readback-fixture-wait');keys('F1');cap('readback-human-help');keys('Escape');text('/continue');keys('Escape');keys('Enter');time.sleep(3);cap('readback-continued')
fresh();cmd('@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts',4);cap('prd-fixture-result');keys('F1');cap('prd-fixture-help');keys('Escape')
