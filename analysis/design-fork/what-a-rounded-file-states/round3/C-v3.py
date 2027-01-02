import numpy as np
rng=np.random.default_rng(7)
def unit(v): return v/np.linalg.norm(v)
def rnd(x,D): return np.round(x,D)
def proj(d,M,eps):
    # least |s| with |M(d-s)|<=eps : project d on ellipsoid
    A=M.T@M; lam,Q=np.linalg.eigh(A); c=Q.T@d
    f=lambda mu: np.sum(lam*(c/(1+mu*lam))**2)-eps**2
    if f(0)<=0: return np.zeros(3)
    lo,hi=0,1
    while f(hi)>0: hi*=2
    for _ in range(200):
        mid=(lo+hi)/2
        if f(mid)>0: lo=mid
        else: hi=mid
    r=Q@(c/(1+hi*lam)); return d-r
def draw(theta,D,tolerant=0.0,n=2000,size=0.1):
    eps=10.0**(-D); act=0; offs=[]; mv=[]; pm=[]
    for _ in range(n):
        R=np.linalg.qr(rng.normal(size=(3,3)))[0]
        n1=R@np.array([0,0,1.0]); n2=R@np.array([0,np.sin(theta),np.cos(theta)]); n3=R@unit(np.array([1,rng.normal()*.3,rng.normal()*.3]))
        X=rng.uniform(-size,size,3)
        # writer's vertex cache: exact corner, or off it within tolerant*eps of each surface (tolerant kernel)
        N=np.array([n1,n2,n3])
        Xw=X+np.linalg.solve(N,rng.uniform(-1,1,3)*tolerant*eps)
        Np=[];dp=[]
        for nn in N:
            # plane printed as a point on it (own origin, up to size away) and a direction
            t=unit(np.cross(nn,rng.normal(size=3))); P=X+t*rng.uniform(0,size)
            Pp=rnd(P,D); npr=unit(rnd(nn,D)); Np.append(npr); dp.append(npr@Pp)
        Np=np.array(Np); dp=np.array(dp); Vp=rnd(Xw,D)
        C=np.linalg.solve(Np,dp); off=np.linalg.norm(C-Vp)
        d=Np@Vp-dp  # print's signed distance to each printed plane
        pm.append(np.abs(d).max()/eps)
        M=np.linalg.inv(Np)
        offs.append(off/eps)
        if off>eps:
            act+=1; s=proj(d,M,eps); mv.append(np.abs(s).max()/eps)
    offs=np.array(offs); mv=np.array(mv) if mv else np.array([0.])
    return act/n, np.median(offs), offs.max(), np.median(pm), max(pm), np.median(mv), mv.max()
print("theta  tol | active  off med/max (eps_in) | print-to-plane med/max | V shift med/max (eps_in)")
for tol in (0.0,1.0):
  for th in (1.0,0.3,0.24,0.12,0.05,0.02):
    a=draw(th,8,tol)
    print(f"{th:5} {tol:3} | {a[0]:5.2f}  {a[1]:6.2f} {a[2]:8.1f} | {a[3]:5.2f} {a[4]:5.2f} | {a[5]:5.2f} {a[6]:5.2f}")
