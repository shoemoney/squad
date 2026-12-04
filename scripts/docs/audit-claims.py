#!/usr/bin/env python3
"""Inventory every Markdown file and validate literal Squad flags against real help.

This inventories executable claims, not natural-language truth. Historical results
and intended requirements remain explicitly distinct from present implementation.
"""
import argparse
from collections import defaultdict
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import tempfile
ROOT=Path(__file__).resolve().parents[2]

def help_index(binary):
    index={}
    with tempfile.TemporaryDirectory(prefix='squad-doc-help-') as home:
        env={'HOME':home,'PATH':os.defpath,'TERM':'dumb','NO_COLOR':'1'}
        def visit(path):
            text=subprocess.check_output([str(binary),*path,'--help'],cwd=home,env=env,text=True)
            section=re.search(r'^Commands:\n(.*?)(?=^\S|\Z)',text,re.M|re.S)
            children=re.findall(r'^  ([a-z][a-z0-9_-]*)\s',section[1],re.M) if section else []
            index[' '.join(path)]={'text':text,'children':children,'flags':sorted(set(re.findall(r'(?<!\w)--[a-z][a-z0-9-]*|(?<!\w)-[a-zA-Z](?!\w)',text)))}
            if path and path[-1]=='help':return
            for child in children:visit(path+[child])
        visit([])
    return index

def snippets(text):
    candidates=re.findall(r'(?<!`)`([^`\n]+)`(?!`)',text)
    candidates += [l.strip() for l in text.splitlines() if re.match(r'^\s*(?:\$ )?(?:(?:[A-Z_]+=[^ ]+)\s+)*squad(?:\s|$)',l)]
    for snippet in sorted(set(candidates)):
        if re.match(r'(?:(?:CARGO_[A-Z_]+=[^ ]+)\s+)*(?:cargo|gh)\s',snippet):continue
        m=re.search(r'(?:^|[ /])squad\s+(.+)',snippet)
        if not m:continue
        prefix=snippet[:m.start()].strip()
        if prefix and not re.fullmatch(r'(?:[A-Z_]+=[^ ]+\s*)+|(?:.*[|;&])|exec|/[^ ]*',prefix):continue
        if snippet.startswith('SQUAD_BIN='):continue
        if re.match(r'(?:\d+\.\d+|\[global flags\]|Start a new)',m[1]):continue
        try:tokens=shlex.split(m[1].split(' #',1)[0])
        except ValueError:continue
        if tokens:yield snippet,tokens

def check(tokens,index):
    path=[];i=0;flags=[]
    while i<len(tokens):
        t=tokens[i];help=index[' '.join(path)]
        if t=='--':break
        if t.startswith('-') and t!='-':
            flag=t.split('=')[0];flags.append(flag)
            line=next((l for l in help['text'].splitlines() if re.search(r'(?<!\S)'+re.escape(flag)+r'(?=\s|=|,|$)',l)), '')
            if '=' not in t and re.search(re.escape(flag)+r'\s+<',line):i+=1
            elif flag in ('-r','--resume') and i+1<len(tokens) and re.fullmatch(r'[0-9a-f-]{8,}',tokens[i+1]):i+=1
        elif t in help['children'] and (not path or path[-1]!='help'):path.append(t)
        else:break
        i+=1
    flags.extend(t.split('=')[0] for t in tokens[i:] if re.fullmatch(r'--[a-z][a-z0-9-]*(?:=.*)?|-[a-zA-Z]',t))
    # Reference notation --free|--cheap is a choice, not one literal flag.
    flags=[part for f in flags for part in f.split('|') if re.fullmatch(r'--[a-z][a-z0-9-]*|-[a-zA-Z]',part)]
    return ' '.join(path),sorted(set(flags)-set(index[' '.join(path)]['flags']))

def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--binary',type=Path,required=True);ap.add_argument('--output',type=Path,required=True);args=ap.parse_args()
    index=help_index(args.binary.resolve());files=sorted(set(subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard','*.md'],cwd=ROOT,text=True).splitlines()))
    # Index implementation and tests only; Markdown never supplies claim authority.
    sources=defaultdict(list)
    for folder in ('crates','scripts','.github/workflows'):
        for p in (ROOT/folder).rglob('*'):
            if p.is_file() and p.suffix in ('.rs','.py','.sh','.toml','.yml') and 'scripts/docs' not in str(p):
                for token in set(re.findall(r'\b(?:SQUAD_[A-Z0-9_]+|OPENROUTER_[A-Z0-9_]+)\b',p.read_text(errors='replace'))):sources[token].append(str(p.relative_to(ROOT)))
    for p in (ROOT/'install.sh',ROOT/'setup.sh'):
        for token in set(re.findall(r'\bSQUAD_[A-Z0-9_]+\b',p.read_text())):sources[token].append(p.name)
    rows=[];errors=[];unknown=[]
    for name in files:
        text=(ROOT/name).read_text(errors='replace');commands=[]
        # The audit reports contain quoted examples about the audit itself; do not
        # recursively interpret their result tables as new executable instructions.
        if not name.startswith(('docs/reports/v1.0.0-docs-', 'docs/reports/v1.0.0-claim-audit/')):
            for snippet,tokens in snippets(text):
                path,bad=check(tokens,index)
                first=tokens[0]
                if not first.startswith(('-', '<', '[', '$', '…', '...')) and first not in index['']['children'] and not first.isupper():
                    unknown.append({'file':name,'snippet':snippet,'command':first})
                commands.append({'snippet':snippet,'help_path':path or '(root)','bad_flags':bad})
                if bad:errors.append({'file':name,'snippet':snippet,'bad_flags':bad})
        variables={token:sources.get(token,[]) for token in sorted(set(re.findall(r'\b(?:SQUAD_[A-Z0-9_]+|OPENROUTER_[A-Z0-9_]+)\b',text)))}
        rows.append({'file':name,'commands':commands,'variables':variables,'lines':len(text.splitlines())})
    args.output.write_text(json.dumps({'help_pages':len(index),'help_paths':list(index),'files':rows,'invalid_flags':errors,'unknown_commands':unknown},indent=2)+'\n')
    print(f'{len(rows)} files inventoried; {len(index)} help pages; {sum(len(r["commands"]) for r in rows)} literal CLI examples; {len(errors)} invalid flag examples')
    for e in errors:print(e)
    for e in unknown:print('historical or unsupported command:',e)
    active_unknown=[e for e in unknown if not e['file'].startswith(('docs/prd/','docs/plans/','docs/reports/','docs/media/','docs/milestones/'))]
    raise SystemExit(bool(errors or active_unknown))
if __name__=='__main__':main()
