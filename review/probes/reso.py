import sys; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
import random; random.seed(3)
def unit(v):
    n=sqrt(sum(x*x for x in v)); return [x/n for x in v]
def cr(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
import mpmath as mp; mp.mp.dps=40; M=mp.mpf
for a,c in [(100,100),(1,100),(100,1),(1,1.5)]:
  for part in (.6,.99,.9999,1-1e-6,1-1e-7):
    rows=[];meta=[]
    for i in range(120):
        ax=unit([random.gauss(0,1) for _ in range(3)]);u=unit(cr(ax,[random.gauss(0,1) for _ in range(3)]))
        t=random.choice([0,.3,.7,1.5,1e-2]); n=unit([cos(t)*ax[j]+sin(t)*u[j] for j in range(3)]); h=hypot(a*sin(t),c*cos(t))
        # put the cap by the world's origin
        up=cos(t); S=[a*a*(n[j]-ax[j]*up)+c*c*ax[j]*up for j in range(3)]; tip=[x/h for x in S]
        o=[-x+random.uniform(-.01,.01) for x in tip]; p=[o[j]+n[j]*h*part for j in range(3)]
        rows.append('S '+fr([a,c]+o+ax+u+p+n+cr(n,u if t<1 else ax))); meta.append((o,p))
    out=run(N0:='/tmp/claude-0/s/931986972901/scratchpad/n4/gb','review_n4_probe::n4_io',rows,1e-9,'reso')
    w=0
    for l,(o,p) in zip(out,meta):
        f=l.split()
        if f[6][0] not in 'PA' or f[6]=='AC': continue
        ax=[M(float(x)) for x in f[:3]];n=[M(float(x)) for x in f[3:6]]; z=[float(x) for x in f[7:]]
        cc,u_,w_=z[0:6:2],z[6:12:2],z[12:18:2]; su,sv=z[18],z[20]
        for t in range(12):
            P=[M(cc[j])+M(su)*mp.cos(t)*M(u_[j])+M(sv)*mp.sin(t)*M(w_[j]) for j in range(3)]
            q=[P[j]-M(o[j]) for j in range(3)]; na=mp.sqrt(sum(x*x for x in ax)); H=sum(q[j]*ax[j] for j in range(3))/na; R=mp.sqrt(max(sum(x*x for x in q)-H*H,0))
            d=float(abs(sdist(a,c,L(mp.nstr(R,25)),L(mp.nstr(H,25))))); s=max(su,sv)
            allow=1.1e-16*(32*2*s+ s*2*pi)+4*2.2e-16*float(mp.sqrt(sum(x*x for x in P)))
            w=max(w,d/allow)
    print(a,c,part,'miss/allowance %.3g'%w)
