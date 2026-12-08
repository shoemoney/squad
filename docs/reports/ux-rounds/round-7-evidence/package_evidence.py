"""Render recorded ANSI consistently, copy references and inventory evidence."""
from native_review import *
import shutil

def package():
    discarded=['setup-80x24','setup-120x36','menus-80x24','probe-root-question-mark','probe-result-help','enter-chain-80x24','guided-chain-80x24','guided-chain-120x36','navigation-80x24','navigation-120x36','theme-dark','theme-light','theme-dracula','theme-mono','cancelled-contest-80x24','cancelled-contest-120x36','cancel-verified-80x24','cancel-verified-120x36','lifecycle-ctrl-c','restore-config-error']
    for name in discarded:
        if (OUT/name).exists(): shutil.rmtree(OUT/name)
    count=0
    for folder in sorted(OUT.iterdir()):
        if not folder.is_dir(): continue
        manifest=folder/'events.jsonl'
        if not manifest.exists(): continue
        theme=json.loads(manifest.read_text().splitlines()[0])['theme']
        for ansi in folder.glob('[0-9]*.ansi'):
            png=ansi.with_suffix('.png')
            if not png.exists(): continue
            with Image.open(png) as im: w,h=im.size
            if '--quick' not in sys.argv: raster(ansi.read_text(),png,w//9,h//19,theme)
            count+=1
    refs=OUT/'references'; refs.mkdir(exist_ok=True)
    pairs=OUT/'side-by-side'; pairs.mkdir(exist_ok=True)
    for app in ['lazygit','gitui','btop','helix','yazi','k9s']:
        for geometry,squad_geometry in [('80x24','80x24'),('140x42','120x36')]:
            for kind in ['main','help']:
                src=ROOT/f'docs/reports/ux-rounds/reference-tuis/{app}/{geometry}-{kind}.png'
                dst=refs/f'{app}-{geometry}-{kind}.png'; shutil.copy2(src,dst)
                if src.with_suffix('.txt').exists(): shutil.copy2(src.with_suffix('.txt'),dst.with_suffix('.txt'))
                squad=OUT/f'navigation-complete-{squad_geometry}'/('054-composer-help.png' if kind=='help' else '053-chat.png')
                if not squad.exists():
                    squad=next((OUT/f'navigation-complete-{squad_geometry}').glob('*-composer-help.png' if kind=='help' else '*-chat.png'))
                a,b=Image.open(squad).convert('RGB'),Image.open(dst).convert('RGB')
                im=Image.new('RGB',(a.width+b.width+24,max(a.height,b.height)+30),'#222222')
                draw=ImageDraw.Draw(im); draw.text((2,4),f'Squad {squad_geometry}: ANSI rasterization',font=FONT,fill='white'); draw.text((a.width+24,4),f'{app} {geometry}: reference screenshot',font=FONT,fill='white')
                im.paste(a,(0,30)); im.paste(b,(a.width+24,30)); im.save(pairs/f'{app}-{geometry}-{kind}.png')
    rows=[]
    for path in sorted(OUT.rglob('*')):
        if path.is_file() and 'state' not in path.relative_to(OUT).parts and path.name not in ('inventory.json','index.md','package-summary.json') and '__pycache__' not in path.parts:
            rows.append({'path':str(path.relative_to(OUT)),'bytes':path.stat().st_size,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()})
    (OUT/'inventory.json').write_text(json.dumps(rows,indent=2)+'\n')
    lines=['# Round 7 evidence','',f'{count} real PTY frames, rasterized from ANSI. PNGs are not native terminal screenshots. Text and ANSI are authoritative for contents; pyte does not model terminal DIM or bold font weight. See ../round-7.md for limitations.','', '| Run | Frames | Evidence |','|---|---:|---|']
    for folder in sorted(OUT.iterdir()):
        if folder.is_dir() and (folder/'events.jsonl').exists():
            frames=sorted(folder.glob('[0-9]*.png'))
            links=' · '.join(f'[{p.stem}]({folder.name}/{p.name}) ([text]({folder.name}/{p.with_suffix(".txt").name}))' for p in frames)
            lines.append(f'| {folder.name} | {len(frames)} | {links or "Nonvisual PTY/CLI evidence"} |')
    (OUT/'index.md').write_text('\n'.join(lines)+'\n')
    print(json.dumps({'frames':count,'files':len(rows),'bytes':sum(r['bytes'] for r in rows)}))

if __name__=='__main__': package()
