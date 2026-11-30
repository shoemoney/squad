import os,subprocess as s,time,json,pathlib
repo=os.getcwd(); E=pathlib.Path(repo+'/docs/reports/ux-rounds/round-5-evidence/look'); os.environ['DISPLAY']=':1'
def run(a):
 with (E/'keys.log').open('a') as f:f.write(json.dumps(a,ensure_ascii=False)+'\n')
 return s.run(a,text=True,capture_output=True)
def tm(*a):return run(['tmux','-L','squad-look-r5',*a]).stdout.strip()
def start(name,theme='dark',w=80,h=24,scenario='happy',members=12,fs=11):
 env=['env','-u','NO_COLOR','-u','COLORTERM','SQUAD_THEME='+theme,'COLORTERM=truecolor']
 if theme=='mono':env+=['NO_COLOR=1']
 if theme=='16':env=['env','-u','NO_COLOR','-u','COLORTERM','TERM=xterm','SQUAD_THEME=dark']
 tm('new-session','-d','-s',name,'-x',str(w),'-y',str(h),*env,repo+'/scripts/offline-room.sh','--run','--scenario',scenario,'--members',str(members))
 tm('set-option','-t',name,'status','off')
 bg,fg=('#ffffff','#202020') if theme=='light' else ('#101418','#dddddd')
 p=s.Popen(['xterm','-T','squad-look-'+name,'-geometry',f'{w}x{h}+0+0','-fa','DejaVu Sans Mono','-fs',str(fs),'-bg',bg,'-fg',fg,'-e','tmux','-L','squad-look-r5','attach','-t',name],stdout=s.DEVNULL,stderr=s.DEVNULL)
 time.sleep(1)
 ids=s.check_output(['xdotool','search','--name','^squad-look-'+name+'$'],text=True).split(); wid=ids[-1]
 (E/(name+'-window.json')).write_text(json.dumps({'window':wid,'pid':p.pid,'theme':theme,'requested_cells':[w,h],'font_pt':fs}))
 return wid
def key(wid,*keys):run(['xdotool','key','--window',wid,'--clearmodifiers',*keys]);time.sleep(.3)
def type(wid,text):run(['xdotool','type','--window',wid,'--clearmodifiers','--delay','1',text]);time.sleep(.2)
def cap(name,wid,label):
 time.sleep(.3); stem=name+'--'+label
 (E/(stem+'.txt')).write_text(tm('capture-pane','-p','-t',name))
 (E/(stem+'.ansi')).write_text(tm('capture-pane','-e','-p','-t',name))
 run(['import','-window',wid,str(E/(stem+'.png'))])
 (E/(stem+'-size.txt')).write_text(tm('display-message','-p','-t',name,'#{pane_width}x#{pane_height}'))
def close(name,wid):key(wid,'ctrl+c');time.sleep(.3);tm('kill-session','-t',name)
if __name__=='__main__':
 wid=start('dark80');cap('dark80',wid,'empty');key(wid,'F1');cap('dark80',wid,'help');key(wid,'Escape');type(wid,'@all hello');key(wid,'Return');time.sleep(2);cap('dark80',wid,'replies');print(wid)
