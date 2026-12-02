from drive import *
for sc in ['fail-once-429','fail-once-500']:
 r=Room(sc);s=r.s;enter(s,'@member0 @member1 Why test software?');time.sleep(6);cap(s,sc+'--failure-proof');key(s,'F6');key(s,'Up');time.sleep(.3);cap(s,sc+'--up');key(s,'Up');time.sleep(.3);cap(s,sc+'--up2');key(s,'t');time.sleep(.2);cap(s,sc+'--retry-proof');time.sleep(4);cap(s,sc+'--success-proof');key(s,'t');time.sleep(.3);cap(s,sc+'--repeat-refused');r.close()
