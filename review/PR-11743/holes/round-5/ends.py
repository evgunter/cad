"""how far the ends of every whole-loop edge that came back stand from its vertex"""
from mut import *
import glob
for s in sys.argv[1:]:
    w=(0,)
    for p in glob.glob(f'x/rv5-head-{s}/*.back'):
        f=F(p)
        for e in f.edges():
            a=args(f.r[e]); c=f.spline(f.curve3(ref(a[3])))
            if a[1]!=a[2] or c is None: continue
            C=cev(c,np.array(dom(c)))[0]; w=max(w,(np.linalg.norm(C-f.vert(ref(a[1])),axis=1).max(),os.path.basename(p),e))
    print(s,w)
