import math,random
from math import *
CAP=2*pi*9/64
def s(a,c,x): return 1/sqrt(x/a/a+(1-x)/c/c)
def steps(d,a,c,near,far):
    x1,x0=near**2,far**2
    e1,e0=d/s(a,c,x1),d/s(a,c,x0)
    q1=e1/(2*x1) if x1>0 else inf; q0=e0/(2*x0) if x0>0 else inf
    if x1<=x0 or .5*e1<=e0-x0*q1: p,q=.5*e1,q1
    elif x0>0 and .5*e0<=e1-x1*q0: p,q=.5*e0,q0
    else:
        q=(e1-e0)/(x1-x0); p=min(e1-x1*q,e0-x0*q)
    st=lambda p: inf if sqrt(p/2)>1 else 4*asin(sqrt(p/2))
    return 2*atan(sqrt(2*q)),st(p),(x1,x0,e1,e0)
def tris(nu,nv,poles): return 2*nu*nv-poles*nu
def cnt(w,h): return max(1,ceil(w/min(h,CAP)))
def best(U,V,poles,info):
    x1,x0,e1,e0=info; b=None
    for nu in range(cnt(U,CAP),3000):
        hu=U/nu; Q=tan(hu/2)**2/2
        P=min(e1-x1*Q,e0-x0*Q)
        if P<=0: continue
        hv=inf if P>=2 else 4*asin(sqrt(P/2))
        nv=cnt(V,hv); t=tris(nu,nv,poles)
        if b is None or t<b[0]: b=(t,nu,nv)
        if tris(nu,1,poles)>b[0]: break
    return b
random.seed(1); R=[]
for U in (2*pi,pi/2,):
  for (a,c) in [(1,1),(1,2),(2,1),(1,10),(10,1),(1,100),(100,1)]:
    for lo,hi,poles in [(-pi/2,pi/2,2),(0,pi/2,1),(.6,1.0,0),(.9,pi/2,1),(1.2,pi/2,1),(-.4,.4,0),(1.4,pi/2,1),(1.2,1.4,0)]:
      for part in (.3,.1,.03,.01,.001,1e-4):
        d=part*min(a,c)
        near=1 if lo<=0 else cos(lo); far=cos(max(-lo,hi))
        hu,hv,info=steps(d,a,c,near,far)
        nu,nv=cnt(U,hu),cnt(hi-lo,hv); t=tris(nu,nv,poles)
        b=best(U,hi-lo,poles,info)
        R.append((t/b[0],t,b,(nu,nv),a,c,lo,round(hi,2),part,round(U,2),hu>CAP,hv>CAP))
R.sort(key=lambda r:-r[0])
for r in R[:14]: print(r)
print("cap hu only:"); 
for r in [r for r in R if r[-2] and not r[-1]][:12]: print(r)
import statistics; print(statistics.mean(r[0] for r in R), len(R), sum(r[0]>1.15 for r in R))
big=[r for r in R if r[8]<=.001]; print("small δ worst",big[:4])
