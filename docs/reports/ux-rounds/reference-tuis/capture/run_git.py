import sys; sys.path.insert(0, __import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from cap import *
which = sys.argv[1]; sizes = sys.argv[2:] or ['80x24','140x42']
for size in sizes:
    home = newhome(which, size); repo = WORK/f'repo-{which}-{size}'
    if which == 'lazygit':
        (home/'.config/lazygit').mkdir(parents=True)
        (home/'.config/lazygit/config.yml').write_text('disableStartupPopups: true\nupdate:\n  method: never\ngit:\n  autoFetch: false\n  autoRefresh: false\n')
    make_repo(repo)
    if which == 'gitui': sp.run(['git','remote','add','origin','/nonexistent/demo.git'], cwd=repo)
    c = Cap(which, size, home); c.start(which, repo); c.shot('main')
    if which == 'lazygit':
        c.keys('?'); c.shot('help'); c.keys('Escape')
        c.keys('Down','d'); c.shot('confirm'); c.keys('Escape')
        c.keys('P'); c.shot('input'); c.keys('Enter', wait=3); c.shot('error'); c.keys('Escape','Escape')
        c.keys('D'); c.shot('menu'); c.keys('Escape')
    else:
        c.keys('h'); c.shot('help'); c.keys('Escape')
        c.keys('Down','D'); c.shot('confirm'); c.keys('Escape')
        c.keys('p', wait=2); c.shot('error'); c.keys('Escape')
        c.keys('b'); c.shot('menu'); c.keys('Escape')
    c.stop()
    make_repo(repo, clean=True); c = Cap(which, size, home); c.start(which, repo); c.shot('empty'); c.stop()
    shutil.rmtree(repo, ignore_errors=True)
