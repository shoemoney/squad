import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from cap import *
which = sys.argv[1]; sizes = sys.argv[2:] or ['80x24','140x42']
RUST = '''//! A tiny inventory library.
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub qty: u32,
}

pub struct Inventory {
    items: HashMap<String, Item>,
}

impl Inventory {
    pub fn new() -> Self {
        Self { items: HashMap::new() }
    }

    /// Add `qty` of `name`, creating the entry if needed.
    pub fn add(&mut self, name: &str, qty: u32) {
        let entry = self.items.entry(name.to_string()).or_insert(Item {
            name: name.to_string(),
            qty: 0,
        });
        entry.qty += qty;
    }

    pub fn remove(&mut self, name: &str, qty: u32) -> Result<(), String> {
        match self.items.get_mut(name) {
            Some(item) if item.qty >= qty => {
                item.qty -= qty;
                Ok(())
            }
            Some(_) => Err(format!("not enough {name}")),
            None => Err(format!("unknown item {name}")),
        }
    }
}

fn main() {
    let mut inv = Inventory::new();
    inv.add("bolt", 40);
    println!("{:?}", inv.remove("nut", 1));
}
'''
for size in sizes:
    home = newhome(which, size); work = (Path('/var/tmp/ref-tuis-demo')/f'{which}-{size}'/'project'); shutil.rmtree(work.parent, ignore_errors=True); work.mkdir(parents=True)
    c = Cap(which, size, home)
    if which == 'btop':
        c.start('btop', work); c.shot('main')
        c.keys('F1', wait=1.5); c.shot('help'); c.keys('Escape')
        c.keys('Down','Down'); c.keys('k', wait=1.5); c.shot('confirm'); c.keys('Escape')
        c.keys('Escape', wait=1.5); c.shot('menu'); c.keys('Escape', wait=1)
        c.keys('Down', wait=1); c.keys('f', wait=1.5); c.keys('z','z','z', wait=1.5); c.keys('Enter', wait=2); c.shot('empty'); c.stop()
    elif which == 'helix':
        (work/'src').mkdir(); (work/'src/main.rs').write_text(RUST); (work/'Cargo.toml').write_text('[package]\nname = "inventory"\nversion = "0.1.0"\nedition = "2021"\n'); (work/'README.md').write_text('# inventory\n')
        sp.run(['git','init','-q'],cwd=work)
        e = {'HELIX_RUNTIME': str(Path.home()/'.config/helix/runtime')}
        c.start('hx src/main.rs', work, e); c.shot('main')
        c.keys('Space', wait=1.2); c.shot('help'); c.keys('Escape')
        c.keys('Space','f', wait=1.5); c.shot('picker'); c.keys('Escape')
        c.keys('Space','?', wait=1.5); c.shot('menu'); c.keys('Escape')
        c.keys('i','lit:x','Escape'); c.keys('lit::','lit:q','Enter', wait=1.2); c.shot('error'); c.stop()
        c = Cap(which, size, home); c.start('hx', work, e); c.shot('empty'); c.stop()
    elif which == 'yazi':
        for n,b in [('README.md','# demo\n\nhello\n'),('main.rs','fn main() {}\n'),('data.json','{"a": 1}\n'),('notes.txt','todo\n'),('script.sh','#!/bin/sh\necho hi\n'),('Cargo.toml','[package]\nname="x"\n')]: (work/n).write_text(b)
        (work/'src').mkdir(); (work/'src/lib.rs').write_text('pub fn x() {}\n'); (work/'docs').mkdir(); (work/'docs/guide.md').write_text('# guide\n'); (work/'empty').mkdir()
        (work/'big.bin').write_bytes(os.urandom(300000))
        c.start('yazi', work); c.shot('main')
        c.keys('F1', wait=1.5); c.shot('help'); c.keys('C-c', wait=1)
        c.keys('Space','d', wait=1.2); c.shot('confirm'); c.keys('n', wait=.5); c.keys('Escape')
        c.keys('a', wait=1); c.keys('lit:README.md','Enter', wait=1.2); c.shot('overwrite'); c.keys('Escape','Escape')
        c.keys('lit:g', wait=.3); c.shot('menu'); c.keys('Escape')
        c.stop(); c = Cap(which, size, home); c.start('yazi', work/'empty'); c.shot('empty'); c.stop()
    elif which == 'k9s':
        kc = home/'kubeconfig'
        kc.write_text('apiVersion: v1\nkind: Config\ncurrent-context: demo\nclusters:\n- name: demo\n  cluster:\n    server: https://127.0.0.1:6443\ncontexts:\n- name: demo\n  context:\n    cluster: demo\n    user: demo\nusers:\n- name: demo\n  user:\n    token: none\n')
        c.start('k9s', work, {'KUBECONFIG': str(kc)}); time.sleep(8); c.shot('main')
        c.keys('?', wait=1.5); c.shot('help'); c.keys('Escape')
        c.keys('lit::', wait=1); c.shot('menu'); c.keys('Escape')
        c.keys('lit::', wait=.5); c.keys('lit:pods', 'Enter', wait=8); c.shot('error')
        c.keys('lit::', wait=.5); c.keys('lit:ctx', 'Enter', wait=2); c.keys('C-d', wait=1.5); c.shot('confirm'); c.keys('Escape')
        c.stop()
    shutil.rmtree(work.parent, ignore_errors=True)
