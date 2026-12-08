exec(open('/tmp/find-drive.py').read().split("if __name__")[0])
modes=['debate','tournament','grill','census','survey','probe','forge','forecast','decide','negotiate','blow_it_up','readback','debug','bass_ackwards_prd','crosscheck','trace','rank','tune']
for m in modes:
 keys('F1');keys('/');text('$'+m);keys('Enter');cap(m+'-reference');keys('Enter');cap(m+'-example-draft');keys('C-a');keys('BSpace')
