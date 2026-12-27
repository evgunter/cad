import math, random
from mpmath import mp, mpf, sqrt as msqrt
mp.dps=70
random.seed(11851)
def dot(a,b): return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]
def sub(a,b): return [a[i]-b[i] for i in range(3)]
def mul(a,k): return [c*k for c in a]
def add(a,b): return [a[i]+b[i] for i in range(3)]
def rnd():
    v=[random.uniform(-1,1) for _ in range(3)]; n=math.sqrt(dot(v,v)); return [c/n for c in v]
def cross(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
def feet(o,a,r,p):
    w=sub(p,o); t=dot(w,a)/dot(a,a); off=sub(w,mul(a,t)); q=add(o,mul(a,t))
    w=sub(off,mul(a,dot(off,a)/dot(a,a)))
    rho=math.sqrt(dot(w,w))
    s=r/rho; new=add(q,mul(w,math.sqrt(s*s)))
    nosq=add(q,mul(w,s))
    old=add(q,mul([c/rho for c in w],r))
    return new,old,nosq
def truth(o,a,r,p):
    O,A,P=[[mpf(c) for c in v] for v in (o,a,p)]
    w=sub(P,O); t=dot(w,A)/dot(A,A); off=sub(w,mul(A,t)); rho=msqrt(dot(off,off))
    return add(add(O,mul(A,t)),mul(off,mpf(r)/rho)), rho
U=2.0**-53
def err(f,g): return float(msqrt(sum((mpf(f[i])-g[i])**2 for i in range(3))))
rows=[]
for origin in (0.0,1.0,1e3,1e6):
  for r in (1e-6,1e-3,1.0,1e3,1e6):
    for k in (1e-6,1e-3,0.5,1.0,2.0,1e3,1e6):
      wn=wo=wq=0; bits=0; moved=0; N=300
      for _ in range(N):
        a=rnd(); u=cross(a,rnd()); n=math.sqrt(dot(u,u)); u=[c/n for c in u]; v=cross(a,u)
        o=[random.uniform(-1,1)*origin for _ in range(3)]; th=random.uniform(0,2*math.pi)
        rad=add(mul(u,math.cos(th)),mul(v,math.sin(th)))
        p=add(add(o,mul(rad,r*k)),mul(a,random.uniform(-3,3)*r))
        if p==o: continue
        g,rho=truth(o,a,r,p)
        if rho==0: continue
        try: n_,o_,q_=feet(o,a,r,p)
        except ZeroDivisionError: continue
        size=max([abs(c) for c in o+p]+[r])
        en,eo,eq=[err(f,g)/size/U for f in (n_,o_,q_)]
        wn=max(wn,en);wo=max(wo,eo);wq=max(wq,eq); moved+= n_!=o_
      rows.append((origin,r,k,wn,wo,wq,moved/N))
print("origin r k  worst new, old, no-square (ulps of largest input coordinate), share of feet whose bits moved")
import collections
D=collections.defaultdict(lambda:[0,0,0,0,0])
for o,r,k,a,b,c,m in rows:
    for key in (("k",k),("origin",o),("r",r)):
        d=D[key]; d[0]=max(d[0],a); d[1]=max(d[1],b); d[2]=max(d[2],c); d[3]+=m; d[4]+=1
for key,d in D.items(): print(key, *(f"{x:.4g}" for x in d[:3]), f"moved {d[3]/d[4]:.2f}")
print("worst ratio new/old over cells:", max(((a/b if b else 0),o,r,k,a,b) for o,r,k,a,b,c,m in rows))
# on the wall, axis = z, origin 0: how far is the foot of an on-wall point
wn=wo=0
for _ in range(200000):
    r=10**random.uniform(-3,1); th=random.uniform(0,2*math.pi)
    p=[r*math.cos(th),r*math.sin(th),random.uniform(-1,1)]
    n_,o_,_q=feet([0.0]*3,[0.0,0.0,1.0],r,p)
    wn=max(wn,max(abs(n_[i]-p[i]) for i in range(3))/r/U); wo=max(wo,max(abs(o_[i]-p[i]) for i in range(3))/r/U)
print("on wall, z axis: foot off the point, units of u*r: new",wn,"old",wo)
