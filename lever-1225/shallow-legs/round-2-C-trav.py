import math, random
from mpmath import mp, mpf
mp.prec=300
EPS=1e-9
up=lambda x: math.nextafter(x, math.inf); dn=lambda x: math.nextafter(x,-math.inf)
class I:
    __slots__=('lo','hi')
    def __init__(s,lo,hi=None): s.lo=lo; s.hi=lo if hi is None else hi
    def __add__(a,b): b=b if isinstance(b,I) else I(b); return I(dn(a.lo+b.lo),up(a.hi+b.hi))
    def __sub__(a,b): b=b if isinstance(b,I) else I(b); return I(dn(a.lo-b.hi),up(a.hi-b.lo))
    def __mul__(a,b):
        b=b if isinstance(b,I) else I(b); p=[a.lo*b.lo,a.lo*b.hi,a.hi*b.lo,a.hi*b.hi]; return I(dn(min(p)),up(max(p)))
    def __truediv__(a,b):
        assert b.lo>0 or b.hi<0; p=[a.lo/b.lo,a.lo/b.hi,a.hi/b.lo,a.hi/b.hi]; return I(dn(min(p)),up(max(p)))
def isqrt(a): return I(dn(math.sqrt(a.lo)),up(math.sqrt(a.hi)))
def trav(n, leg, slope, run, seed, how):
    r=random.Random(seed)
    legs=[(r.uniform(0,2*math.pi), leg*r.uniform(0.5,1.5)) for _ in range(n)]
    x0,y0=r.uniform(-50,50),r.uniform(-50,50)
    out=[]
    for lane in ('f','m','i'):
        if lane=='f': c=float; cs=lambda t:(math.cos(t),math.sin(t)); sq=math.sqrt
        if lane=='m': c=mpf; cs=lambda t:(mp.cos(mpf(t)),mp.sin(mpf(t))); sq=mp.sqrt
        if lane=='i':
            c=I; sq=isqrt
            cs=lambda t:(I(dn(math.cos(t)),up(math.cos(t))),I(dn(math.sin(t)),up(math.sin(t))))
        px,py=c(x0),c(y0)
        if how=='bearing':
            for th,l in legs:
                cx,sy=cs(th); px=px+cx*c(l); py=py+sy*c(l)
        out.append((px,py))
    # target: written height, from the f64 pen
    fy=out[0][1]; ty=fy+slope*run   # a written number
    res=[]
    for lane,(px,py) in zip('fmi',out):
        c={'f':float,'m':mpf,'i':I}[lane]; sq={'f':math.sqrt,'m':mp.sqrt,'i':isqrt}[lane]
        dx,dy=c(1.0),c(slope); nn=sq(dx*dx+dy*dy); hx,hy=dx/nn,dy/nn
        gap=c(ty)-py; ln=gap/hy; res.append(px+ln*hx)
    f,m,i=res
    ext=max(abs(float(mpf(f)-m)) for _ in [0])
    return abs(float(mpf(f)-m))/EPS, max(i.hi-f,f-i.lo)/EPS, (i.hi-i.lo)/EPS
for n,leg,slope,run in [(20,50,1/200,100),(20,50,1/5000,100),(20,5,1/200,10),(20,5,1/5000,10),(20,0.05,1/200,0.1),(20,0.05,1/5000,0.1),(8,100,1e-4,100),(20,50,1/1000,100),(20,50,1/50,100)]:
    te=[];en=[];wd=[]
    for s in range(300):
        a,b,w=trav(n,leg,slope,run,s,'bearing'); te.append(a);en.append(b);wd.append(w)
    te.sort();en.sort()
    print(f"n={n} leg~{leg}m slope={slope:.2e} run={run}: true max {te[-1]:.3g} med {te[150]:.3g} | encl(far end) max {en[-1]:.3g} med {en[150]:.3g} min {en[0]:.3g} | refused at 9eps: {sum(e>9 for e in en)}/300, at 1eps: {sum(e>1 for e in en)}/300, true>1: {sum(t>1 for t in te)}")
print('--- larger sites')
for n,leg,slope,run in [(20,100,1/5000,100),(20,100,1/200,100),(20,100,1/1000,100),(20,100,1/10000,100),(40,50,1/5000,100),(20,100,1e-5,100)]:
    te=[];en=[]
    for s in range(300):
        a,b,w=trav(n,leg,slope,run,s,'bearing'); te.append(a);en.append(b)
    te.sort();en.sort()
    print(f"n={n} leg~{leg}m slope={slope:.2e}: true max {te[-1]:.3g} med {te[150]:.3g} | encl max {en[-1]:.3g} med {en[150]:.3g} min {en[0]:.3g} | refused at 9eps {sum(e>9 for e in en)}/300 ; true>1eps {sum(t>1 for t in te)} ; true>10eps {sum(t>10 for t in te)}; refused with true<1: {sum(1 for s in range(0))}")
