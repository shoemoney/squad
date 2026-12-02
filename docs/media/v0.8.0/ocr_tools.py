"""Read original and contrast-normalized evidence without changing the artifact."""
import csv, io, subprocess, tempfile
from pathlib import Path
from PIL import Image, ImageOps

def views(path, tsv=False):
    def read(p):
        args=['tesseract',str(p),'stdout','--psm','11']
        if tsv: args.append('tsv')
        return subprocess.check_output(args,stderr=subprocess.DEVNULL,text=True)
    result=[read(path)]
    with tempfile.TemporaryDirectory(prefix='squad-ocr-') as tmp:
        p=Path(tmp)/'contrast.png'
        ImageOps.autocontrast(Image.open(path).convert('L')).save(p)
        result.append(read(p))
    return result

def read_text(path):
    return '\n'.join(views(path))

def word_boxes(path):
    found={}
    for data in views(path,True):
        for r in csv.DictReader(io.StringIO(data),delimiter='\t'):
            if r.get('text','').strip() and float(r.get('conf','-1'))>=0:
                key=tuple(r[k] for k in ['left','top','width','height','text'])
                found[key]=r
    return list(found.values())
