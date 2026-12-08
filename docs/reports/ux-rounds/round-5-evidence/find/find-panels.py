exec(open("/tmp/find-extras.py").read().rsplit("\nif __name__",1)[0])
fresh();cap('idle-80');shot('idle-80')
for name,key in [('models','F8'),('grid','F5'),('diagnostics','F12'),('search','C-f'),('palette','C-p')]:
 keys(key);cap(name+'-80');keys('F1');cap(name+'-help-80');shot(name+'-help-80');keys('Escape');keys('Escape')
cmd('/help commands',.2);cap('commands-80');keys('PgDn');cap('commands-80-bottom');keys('Escape')
cmd('/help export',.2);cap('export-reference-80');keys('PgDn');cap('export-reference-80-bottom');keys('Escape')
keys('C-p');text('Ctrl+L');cap('palette-ctrl-l');keys('Escape');keys('C-p');text('C-l');cap('palette-c-l');keys('Escape')
keys('C-z');cap('suspend-notice');shot('suspend-notice');keys('Escape')
keys('F1');keys('/');text('keyboard');keys('Enter');cap('keyboard-reference');keys('PgDn');cap('keyboard-reference-bottom');keys('Escape')
for scenario in ['auth-401','rate-429','server-500','partial-stream','one-member-offline','accounting-timeout']:
 fresh(scenario);cmd('@all Why test software?',3);cap(scenario+'-80');keys('F1');cap(scenario+'-help-80');shot(scenario+'-help-80');keys('Escape')
