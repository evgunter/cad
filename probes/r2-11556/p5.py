# fuzz 2: stepped interfaces at several heights: upper = lower chain with some points raised, moved or sunk
import random
from lib import *
import p3
from p3 import Prof,Bod,oracle
def mk(pts,bs,side,rv):
    p=Prof.__new__(Prof); p.pts=pts; p.b=bs; p.side=side; p.rv=rv; p.k=0; return p
def okb(p,q,b):
    if b==0: return True
    if q[0]-p[0]<1e-9: return False
    fl=abs(math.atan2(q[1]-p[1],q[0]-p[0])); return abs(2*math.atan(b))+fl<math.pi/2-1e-3
def gen(rng):
    rv=rng.random()<.35; x0,x1=(rng.choice([0,.5]),2) if rv else (-2,2)
    n=rng.choice([3,4,5,6]); xs=sorted(rng.sample([x0+(x1-x0)*k/16 for k in range(1,16)],n-1)); xs=[x0]+xs+[x1]
    z=rng.choice([0,.25]); lp=[(xs[0],z)]
    for i in range(1,len(xs)):
        r=rng.random()
        if r<.5: lp.append((xs[i],z))
        else:
            z2=rng.choice([0,.25,.5,-.25])
            if r<.7 and i<len(xs)-1: lp+= [(xs[i],z),(xs[i],z2)] if z2!=z else [(xs[i],z)]
            else: lp.append((xs[i],z2))
            z=z2
    lb=[rng.choice([0,0,.2,-.2,.35]) if p[1]!=q[1] else rng.choice([0,0,0,-.2]) for p,q in zip(lp,lp[1:])]
    lb=[b if okb(p,q,b) else 0 for b,p,q in zip(lb,lp,lp[1:])]
    up=[]; 
    lift=[rng.choice([0]*8+[.1,.1,.25,-.05]) for _ in lp]
    move=[0]*len(lp)
    for i in range(1,len(lp)-1):
        if rng.random()<.25: move[i]=rng.choice([.06,-.06,.03])
    for i,(x,zz) in enumerate(lp): up.append((x+move[i],zz+lift[i]))
    if any(q[0]<p[0]-1e-12 for p,q in zip(up,up[1:])): return None
    if any(math.hypot(q[0]-p[0],q[1]-p[1])<1e-9 for p,q in zip(up,up[1:])): return None
    ub=[(b if rng.random()<.6 else rng.choice([0,.2,-.2,.35,-.35])) for b in lb]
    ub=[b if okb(p,q,b) else 0 for b,p,q in zip(ub,up,up[1:])]
    A=Bod.__new__(Bod); B=Bod.__new__(Bod)
    for s,p,bb,side in ((A,lp,lb,-1),(B,up,ub,1)):
        s.rv=rv; s.pr=mk(p,bb,side,rv); s.w=1 if side<0 else rng.choice([1,1.5]); s.side=side; s.c=(0,0) if side<0 or rv else (0,rng.choice([0,0,.25])); s.t=0
    return A,B
def bad(b):
    # collinear or doubled vertices the profile door refuses
    return False

def g5(rng):
    while True:
        g=gen(rng)
        if g is None: continue
        deep=False
        for i in range(400):
            x=-2+4*(i+.5)/400; y=0 if g[0].rv else -.5
            p,q=g[0].h(x,y),g[1].h(x,y)
            if p is not None and q is not None and p-q>1e-6: deep=True;break
        if not deep or rng.random()<.1: break
    return g[0],g[1],rng.choice([0,0,0,0,-30*EPS]),rng.random()<.4
if __name__=="__main__": p3.run(g5,5)
