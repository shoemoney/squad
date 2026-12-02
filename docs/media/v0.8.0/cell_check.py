"""Measure high-contrast terminal glyph pixels against each row's background.
A row median distinguishes text from both dark and light/selected backgrounds.
This is a source-raster cell check, before card borders, padding or scaling.
"""
from PIL import Image
import numpy as np
def ink_bounds(image):
 a=np.asarray(image.convert('RGB')).astype('int16');background=np.median(a,axis=1,keepdims=True);mask=np.max(np.abs(a-background),axis=2)>=75
 # Full-height one/two-pixel terminal rules and cursors are not text glyphs.
 # Keep every letter/dot component; this only removes uniform vertical rules.
 columns=np.where(mask.sum(axis=0)>=mask.shape[0]*.95)[0];groups=[]
 for column in columns:
  if not groups or column>groups[-1][-1]+1:groups.append([column])
  else:groups[-1].append(column)
 for group in groups:
  if len(group)<=2:mask[:,group]=False
 y,x=np.where(mask)
 return [int(x.min()),int(y.min()),int(x.max())+1,int(y.max())+1] if len(x) else None
def source_check(image,margin):
 box=ink_bounds(image);w,h=image.size
 return dict(ink_bbox=box,required_right_margin_px=margin,right_gap=None if box is None else w-box[2],bottom_gap=None if box is None else h-box[3],pass_=box is not None and w-box[2]>=margin and h-box[3]>=2)
