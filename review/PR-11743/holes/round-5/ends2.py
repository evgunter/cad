"""ends.py over the bodies whose bytes the cut changed, and over the files of stated offset"""
from mut import *
import glob
def worst(p):
    f=F(p); w=(0.,)
    for e in f.edges():
        a=args(f.r[e]); c=f.spline(f.curve3(ref(a[3])))
        if a[1]!=a[2] or c is None: continue
        C=cev(c,np.array(dom(c)))[0]; w=max(w,(float(np.linalg.norm(C-f.vert(ref(a[1])),axis=1).max()),e))
    return w
ch="c9/11-n9 g6/13 g6/38 g6/40 c6/13-n8 c6/13-n9 c6/38-n8 c6/38-n9 c6/40-n7 c6/40-n9 v6/13-d8 v6/13-u5".split()
for q in ch:
    s,n=q.split('/'); print(q,'new',worst(f'x/rv5-head-{s}/{n}.step.back'),'old',worst(f'x/rv4-head-{s}/{n}.step.back'))
for q in ("c6/6-n7","c9/38-n9"):
    s,n=q.split('/'); print(q,'new',worst(f'x/rv5-head-{s}/{n}.step.back'),'old',worst(f'x/rv4-head-{s}/{n}.step.back'))
for g in ("kn/38a","kn/38b","kn/36","kn/1","kn/S","kn/L","kn/T"):
    l=glob.glob(g+"[-+0-9a-z]*.back"); print(g,len(l),max(map(worst,l)) if l else None)
