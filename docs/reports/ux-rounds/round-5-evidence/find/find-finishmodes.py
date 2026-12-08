exec(open('/tmp/find-drive.py').read().split("if __name__")[0])
modes=['debate','tournament','grill','census','survey','probe','forge','forecast','decide','negotiate','blow_it_up','readback','debug','bass_ackwards_prd','crosscheck','trace','rank','tune']
for m in modes[14:]:
 
 if run(T+['display-message','-p','-t','room','#{window_index}']).strip()=='0': keys('C-c');time.sleep(2)
 s.run(T+['new-window','-t','room:0','scripts/offline-room.sh --run --scenario happy'],check=True);s.run(T+['select-window','-t','room:0'],check=True);time.sleep(2)
 keys('F1');keys('/');text('$'+m);keys('Enter');keys('Enter');keys('Enter');time.sleep(3);cap(m+'-after-send');keys('F1');cap(m+'-context');shot(m+'-context');keys('Escape')
 if m=='debate':cmd('@member0 @member1',4)
 if m=='grill':cmd('@member0',4)
 if m=='debug':cmd('/answer O1 resolver returned no address',4)
 if m in ['readback','bass_ackwards_prd','census']:cmd('/continue',4)
 cap(m+'-after-followup')
