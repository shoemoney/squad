from drive import *
s='human';tm('new-session','-d','-s',s,'-x','140','-y','42',str(REPO/'scripts/offline-room.sh')+' --run --scenario human-steps');log(launcher='scripts/offline-room.sh --run --scenario human-steps',session=s);time.sleep(3)
enter(s,'@all $debug DNS resolution fails');time.sleep(10);cap(s,'human--waiting');key(s,'F1');time.sleep(.3);cap(s,'human--help');key(s,'Escape');enter(s,'/answer O1 resolver returned no address');time.sleep(10);cap(s,'human--answered');key(s,'C-c');time.sleep(1)
try:tm('kill-session','-t',s)
except:pass
