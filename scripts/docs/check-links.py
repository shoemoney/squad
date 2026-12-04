#!/usr/bin/env python3
"""Check tracked Markdown destinations/anchors, optionally probe public HTTP links.

No configuration, credentials, dotenv files or application processes are loaded.
External failures are reported as unchecked (network/auth/rate limits are not proof
that a URL is dead). Internal failures always cause a nonzero exit.
"""
import argparse
import concurrent.futures
import html
from html.parser import HTMLParser
import json
import ipaddress
from pathlib import Path
import re
import subprocess
import unicodedata
import urllib.error
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parents[2]

def prose(text):
    lines = []; fence = None
    for line in text.splitlines():
        m = re.match(r"^\s{0,3}(`{3,}|~{3,})", line)
        if m:
            marker = m[1]
            if fence is None: fence = marker
            elif marker[0] == fence[0] and len(marker) >= len(fence): fence = None
            lines.append(""); continue
        lines.append("" if fence else line)
    return re.sub(r"<!--.*?-->", "", "\n".join(lines), flags=re.S)

def no_code(text):
    return re.sub(r"(`+)(.*?)\1", lambda m: " " * len(m[0]), text, flags=re.S)

def slug(text):
    text = re.sub(r"!?\[([^\]]+)\]\([^)]*\)", r"\1", text)
    text = html.unescape(re.sub(r"<[^>]+>", "", text)).replace("`", "").lower()
    return "".join(c for c in text if c in " _-" or unicodedata.category(c)[0] in "LNM").replace(" ", "-")

class Tags(HTMLParser):
    def __init__(self): super().__init__(); self.links = []; self.ids = set()
    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if a.get("id"): self.ids.add(a["id"])
        if tag == "a" and a.get("name"): self.ids.add(a["name"])
        if tag == "a" and a.get("href"): self.links.append(a["href"])
        if tag in ("img", "source", "video", "audio", "script", "iframe") and a.get("src"): self.links.append(a["src"])
        if a.get("poster"): self.links.append(a["poster"])
        if a.get("srcset"): self.links.extend(x.strip().split()[0] for x in a["srcset"].split(",") if x.strip())

def parse(text):
    s = prose(text); tags = Tags(); tags.feed(no_code(s)); anchors = tags.ids.copy(); counts = {}
    lines = s.splitlines()
    for i,line in enumerate(lines):
        m = re.match(r"^\s{0,3}#{1,6}\s+(.+?)\s*#*\s*$", line)
        title = m[1] if m else (lines[i-1] if i and re.fullmatch(r"\s{0,3}(?:=+|-+)\s*",line) and lines[i-1].strip() else None)
        if title:
            base = slug(title); n = counts.get(base,0); counts[base] = n+1; anchors.add(base + (f"-{n}" if n else ""))
    s = no_code(s); refs = {}
    for m in re.finditer(r'^\s{0,3}\[([^\]]+)\]:\s*(?:<([^>]+)>|(\S+))',s,re.M): refs[m[1].lower()] = m[2] or m[3]
    links = list(tags.links)
    # Balanced inline destinations, including parentheses in local filenames.
    pattern = re.compile(r'(?<![!\\])\[([^\]\n]*)\]\(|!\[([^\]\n]*)\]\(')
    for m in pattern.finditer(s):
        i=m.end(); depth=1; dest=""; angle=i<len(s) and s[i]=="<"
        if angle:
            end=s.find(">",i+1)
            if end>=0: links.append(s[i+1:end])
            continue
        while i<len(s):
            c=s[i]
            if c=="\\" and i+1<len(s): dest+=s[i+1];i+=2;continue
            if c=="(": depth+=1
            if c==")":
                depth-=1
                if depth==0:break
            if c.isspace() and depth==1:break
            dest+=c;i+=1
        if dest:links.append(dest)
    for m in re.finditer(r'!?\[([^\]\n]+)\](?:\[([^\]\n]*)\])?',s):
        if m.end()<len(s) and s[m.end()]=="(":continue
        key=(m[2] or m[1]).lower()
        if key in refs:links.append(refs[key])
    links.extend(re.findall(r'<(https?://[^>\s]+)>',s))
    # GitHub also autolinks bare HTTP URLs outside code examples.
    for u in re.findall(r'https?://[^\s<>"\'\[\]]+', s):
        u=u.rstrip('.,;:!?*_')
        while u.endswith(')') and u.count(')')>u.count('('): u=u[:-1]
        links.append(u)
    return anchors, list(dict.fromkeys(html.unescape(u) for u in links))

def probe(url):
    parts=urllib.parse.urlsplit(url)
    host=(parts.hostname or "").lower()
    reserved=host in ("localhost","example.com","example.org","example.net") or host.endswith((".localhost",".invalid",".example",".test"))
    try: reserved=reserved or not ipaddress.ip_address(host).is_global
    except ValueError: pass
    if reserved or parts.username or parts.password:
        return {"url":url,"result":"unchecked","reason":"example/local/private or credential-bearing URL; not a public documentation endpoint"}
    try:
        req=urllib.request.Request(url,headers={"User-Agent":"Squad-docs-link-check/1.0"})
        with urllib.request.urlopen(req,timeout=15) as response:
            return {"url":url,"status":response.status,"result":"success" if response.status<400 else "unchecked"}
    except (OSError,ValueError,urllib.error.URLError) as e:
        return {"url":url,"result":"unchecked","reason":str(e)}

def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument("--external",action="store_true");ap.add_argument("--output",type=Path);args=ap.parse_args()
    files=subprocess.check_output(["git","ls-files","--cached","--others","--exclude-standard","*.md"],cwd=ROOT,text=True).splitlines()
    files=sorted(set(files)); parsed={p:parse((ROOT/p).read_text(errors="replace")) for p in files}; broken=[]; external={}; count=0
    for name,(_,links) in parsed.items():
        for url in links:
            count+=1; parts=urllib.parse.urlsplit(url)
            if parts.scheme in ("http","https"):
                external.setdefault(url,[]).append(name);continue
            if parts.scheme or url.startswith("//"):continue
            path=urllib.parse.unquote(parts.path); target=(ROOT/path.lstrip("/")) if path.startswith("/") else (ROOT/name).parent/path
            if not path:target=ROOT/name
            if not target.exists():broken.append({"file":name,"url":url,"reason":"missing path"});continue
            fragment=urllib.parse.unquote(parts.fragment)
            if fragment and target.is_file() and target.suffix.lower()==".md":
                try:key=str(target.resolve().relative_to(ROOT.resolve()))
                except ValueError:key=None
                anchors=parsed[key][0] if key in parsed else parse(target.read_text(errors="replace"))[0]
                if fragment not in anchors:broken.append({"file":name,"url":url,"reason":"missing anchor"})
    if args.external:
        with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool: results=list(pool.map(probe,external))
    else:results=[{"url":u,"result":"unchecked","reason":"external probing not requested"} for u in external]
    for r in results:r["files"]=external[r["url"]]
    report={"markdown_files":len(files),"destinations":count,"broken_internal":broken,"external":results}
    if args.output:args.output.write_text(json.dumps(report,indent=2)+"\n")
    print(f"{len(files)} Markdown files; {count} destinations; {len(broken)} broken internal; {len(results)} external ({sum(r['result']=='success' for r in results)} successful)")
    for b in broken:print(f"{b['file']}: {b['url']}: {b['reason']}")
    raise SystemExit(bool(broken))
if __name__=="__main__":main()
