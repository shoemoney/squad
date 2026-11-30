exec(open('/tmp/find-extras.py').read().rsplit('\nif __name__',1)[0])
fresh();keys('F1');keys('Tab');keys(*(['Up']*60));cap('index-first')
for i in range(48):
 keys('Enter');cap(f'topic-{i+1:02}');keys('PgDn');cap(f'topic-{i+1:02}-bottom');keys('Tab');keys('Down')
keys('Escape')
