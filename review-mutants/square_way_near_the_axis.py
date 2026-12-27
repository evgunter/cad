import numpy as np, itertools
rng=np.random.default_rng(1)
def cr(a,b): return np.stack([a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]])
def nm(a): return np.sqrt(a[0]*a[0]+a[1]*a[1]+a[2]*a[2])
def of(ax,v):
    r=cr(ax,cr(v,ax)); n=nm(r); ok=n>0
    with np.errstate(all='ignore'): al=r*(1/n)
    return ok,al,cr(ax,al)
N=4_000_000
for R in (1,2,3,7):
 trip=np.array([t for t in itertools.product(range(-R,R+1),repeat=3) if all(t)]).T.astype(float)
 for u in (0,1,2,3,8):
  worst=0;c=np.zeros(3,int);made=0;par=1
  for it in range(5):
    k=rng.integers(0,trip.shape[1],N); a=trip[:,k]/nm(trip[:,k])
    a=a+rng.integers(-2,3,(3,N))*np.spacing(np.abs(a))
    if it%2: a=a*(1+rng.integers(-3,4,N)*1e-9)
    s=rng.uniform(.01,3,N); v=a*s
    v=v+rng.integers(-u,u+1,(3,N))*np.spacing(np.abs(v).max(0))
    w=cr(v,a); r=cr(a,w); n=nm(r); wn=nm(w)
    with np.errstate(all='ignore'): par=min(par,np.nanmin(np.where(n>0,n/wn,1)))
    ok,al,asd=of(a,v); d=np.where(ok,np.abs((al*a).sum(0)),0); made+=ok.sum()
    c+=[(d>t).sum() for t in (1e-12,1e-6,1e-2)]; i=np.argmax(d)
    if d[i]>worst: worst=d[i];W=(a[:,i].tolist(),v[:,i].tolist(),float(nm(asd[:,i])))
  print(R,'ulps',u,'made',made,c,'worst',worst,'least |a x w|/|w|',par,W if worst>1e-14 else '',flush=True)
