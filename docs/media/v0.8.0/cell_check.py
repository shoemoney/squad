"""Measure high-contrast terminal glyph pixels against each row’s flat background.
The longest flat horizontal run identifies background for dark, light and selected rows; a simple row median can mistake a dense bold heading for its background.
This is a source-raster cell check, before card borders, padding or scaling.
"""
from PIL import Image
import numpy as np
def ink_bounds(image,rule_width=2):
 a=np.asarray(image.convert('RGB')).astype('int16');background=[]
 # A long flat run is terminal background, unlike the short strokes of glyphs.
 # Quantization absorbs low-level video compression noise. This handles a bold
 # dense title and a selected picker row without choosing the letters as paper.
 for row in a:
  q=row//8;edges=np.r_[0,np.where(np.any(q[1:]!=q[:-1],axis=1))[0]+1,len(row)];lengths=np.diff(edges);i=int(lengths.argmax());background.append(np.median(row[edges[i]:edges[i+1]],axis=0))
 background=np.asarray(background)[:,None,:];mask=np.max(np.abs(a-background),axis=2)>=75
 # Full-height one/two-pixel terminal rules and cursors are not text glyphs.
 # Keep every letter/dot component; this only removes uniform vertical rules.
 columns=np.where(mask.sum(axis=0)>=max(mask.shape[0]-2,mask.shape[0]*.85))[0];groups=[]
 for column in columns:
  if not groups or column>groups[-1][-1]+1:groups.append([column])
  else:groups[-1].append(column)
 for group in groups:
  if len(group)<=rule_width:mask[:,group]=False
 y,x=np.where(mask)
 return [int(x.min()),int(y.min()),int(x.max())+1,int(y.max())+1] if len(x) else None
def source_check(image,margin,rule_width=2):
 box=ink_bounds(image,rule_width);w,h=image.size
 return dict(ink_bbox=box,required_right_margin_px=margin,right_gap=None if box is None else w-box[2],bottom_gap=None if box is None else h-box[3],pass_=box is not None and w-box[2]>=margin and h-box[3]>=2)
