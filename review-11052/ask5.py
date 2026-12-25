"""Asks on a face far from its reference (small face, large body) and on a thin strip: main's finest, then the branch."""
from ask import *
import sys
def run(exe,p,q,ns,w,size,off,loop,target,budget):
    ku,kv,pts,wu=wall(p,q,ns,w); pts=[[tuple(size*x+o for x,o in zip(c,off)) for c in r] for r in pts]
    o=subprocess.run([S+'/'+exe],input=line('m',(p,q),ku,kv,pts,wu,[loop],0.0,target,98,budget)+"\n",capture_output=True,text=True).stdout
    r=[x.split() for x in o.splitlines()]; r=[x for x in r if x[1].startswith('r')]
    if not r: return None
    d=[float(x[x.index('disp')+1]) for x in r]; return min(d),len(r),int(r[-1][7]),r[-1][-1]
rect=lambda a,b:[(a,.2,b,.2),(b,.2,b,.8),(b,.8,a,.8),(a,.8,a,.2)]
J=[]
for p,q in ((2,3),(4,2),(7,2)):
    for nm,off,l in (('at origin',(0,0,0),rect(.1,.9)),('100 sizes off',(70.3,-51.7,48.1),rect(.1,.9)),('1000 sizes off',(703.1,-517.3,481.7),rect(.1,.9)),('strip 1e-3 wide',(0,0,0),rect(.4,.401)),('strip 1e-5 wide',(0,0,0),rect(.4,.40001)),('strip 1e-3, 100 off',(70.3,-51.7,48.1),rect(.4,.401))):
        J.append((p,q,nm,off,l))
i,n=int(sys.argv[1]),int(sys.argv[2])
for p,q,nm,off,l in J[i::n]:
    m=run('ask2_main',p,q,1,3,1.0,off,l,0,30_000_000); b=run('ask2_new',p,q,1,3,1.0,off,l,0,30_000_000)
    print(f"({p},{q}) {nm:20} main {m[0]:.2e} in {m[1]} rounds work {m[2]} {m[3]} | branch {b[0]:.2e} in {b[1]} work {b[2]} {b[3]}  ratio {b[0]/m[0]:.2g}",flush=True)
