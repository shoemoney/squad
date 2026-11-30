from drive import *
# Invoked ONLY under sudo unshare -m -n --propagation private, then sudo -u shoemoney.
(E/'namespace.txt').write_text(sp.check_output(['readlink','/proc/self/ns/net','/proc/self/ns/mnt'],text=True))
r=Room('slow',size=(80,24),delay=1800);s=r.s
tm('set-option','-g','status','off');tm('resize-window','-t',s,'-x','80','-y','24');enter(s,'@all $debate Compare designs @judge');time.sleep(4);enter(s,'@member0 @member1');time.sleep(.5);cap(s,'after-network--before')
sp.run(['sudo','-n','ip','link','set','lo','down'],check=True);log(network='private loopback down');time.sleep(12);key(s,'Escape');time.sleep(.2);cap(s,'after-network--down')
sp.run(['sudo','-n','ip','link','set','lo','up'],check=True);log(network='private loopback restored');time.sleep(25);cap(s,'after-network--restored');enter(s,'/stop');time.sleep(2);cap(s,'after-network--stop');enter(s,'@member0 after network restored');time.sleep(6);cap(s,'after-network--next');r.close()
