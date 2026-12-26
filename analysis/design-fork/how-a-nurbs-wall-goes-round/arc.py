import math, numpy as np
from math import comb
def mulb(a,b):
    m,n=len(a)-1,len(b)-1
    r=np.zeros((m+n+1,)+a.shape[1:])
    for i in range(m+1):
        for j in range(n+1): r[i+j]+=comb(m,i)*comb(n,j)/comb(m+n,i+j)*a[i]*b[j]
    return r
def spans(th,n):
    d=th/n; c=math.cos(d/2); out=[]
    for k in range(n):
        a=k*d
        out.append(np.array([[math.cos(a),math.sin(a),1],[math.cos(a+d/2),math.sin(a+d/2),c],[math.cos(a+d),math.sin(a+d),1]]))
    return out,c
def ev(s,t):
    n=len(s)-1; B=[comb(n,i)*t**i*(1-t)**(n-i) for i in range(n+1)]
    return sum(b*p for b,p in zip(B,s))
def dends(s): n=len(s)-1; return n*(s[1]-s[0]), n*(s[-1]-s[-2])
def report(name,sp,closed):
    j=0
    for a,b in zip(sp,sp[1:]): j=max(j,np.abs(dends(a)[1]-dends(b)[0]).max(),np.abs(a[-1]-b[0]).max())
    hs=eu=0
    if closed:
        A,B=sp[-1],sp[0]; hs=np.abs(dends(A)[1]-dends(B)[0]).max()
        eud=lambda s,e:(lambda p,d:(d[:2]*p[2]-p[:2]*d[2])/p[2]**2)(s[0] if e==0 else s[-1],dends(s)[e])
        eu=np.abs(eud(A,1)-eud(B,0)).max()
    w=np.concatenate([s[:,2] for s in sp]); rad=0; sd=[]
    for s in sp:
        for t in np.linspace(0,1,201):
            p=ev(s,t); rad=max(rad,abs(math.hypot(p[0],p[1])/p[2]-1))
            h=1e-5; t2=min(max(t,h),1-h); q=[ev(s,t2-h),ev(s,t2+h)]
            a=[math.atan2(x[1],x[0]) for x in q]; sd.append(((a[1]-a[0])%(2*math.pi))/(2*h))
    print(f"{name:34s} deg {len(sp[0])-1} spans {len(sp)} joint {j:.1e} seam(hom) {hs:.2f} seam(eucl) {eu:.1e} w {w.min():.3f}..{w.max():.3f} ratio {w.max()/w.min():.2f} radius {rad:.0e} speed ratio {max(sd)/min(sd):.2f}")
for deg in (90,100,200,270,340,360):
  th=math.radians(deg)
  for n in sorted({max(1,math.ceil(deg/95.625)),max(1,math.ceil(deg/95.625))+1}):
    sp,c=spans(th,n); s=2*(1-c)
    # linear factors, homogeneous C1 at joints; free first slope chosen by symmetric scan
    best=None
    for g in np.linspace(-0.999,1,4001):
        e=[(1,1+g)]
        ok=e[0][1]>0
        for _ in range(n-1):
            a0,a1=e[-1]; sl=(a1-a0)+2*s*a1; e.append((a1,a1+sl)); ok&=a1+sl>0
        if not ok: continue
        w=np.concatenate([mulb(q,np.array(x)[:,None])[:,2] for q,x in zip(sp,e)])
        if w.min()<=0: continue
        r=w.max()/w.min()
        if best is None or r<best[0]: best=(r,e)
    if n>1: report(f"{deg} cubic, linear factors",[mulb(q,np.array(x)[:,None]) for q,x in zip(sp,best[1])],deg==360)
    f=np.array([1,1+s/2,1])[:,None]
    report(f"{deg} quartic, one factor",[mulb(q,f) for q in sp],deg==360)
