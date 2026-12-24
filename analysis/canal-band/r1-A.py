import numpy as np
def spine(Ra,Rb,th):
    y=Rb*np.sin(th); z=np.sqrt(Ra**2-y**2); return np.stack([Rb*np.cos(th),y,z],-1)
def marg(R1,R2,r,sa,sb,n=400001):
    Ra,Rb=R1+sa*r,R2+sb*r
    if Rb>=Ra: return None
    th=np.linspace(0,2*np.pi,n); c=spine(Ra,Rb,th)
    d1=np.gradient(c,th,axis=0); d2=np.gradient(d1,th,axis=0)
    t=d1/np.linalg.norm(d1,axis=1)[:,None]
    kv=(d2-(d2*t).sum(1)[:,None]*t)/(np.linalg.norm(d1,axis=1)**2)[:,None]
    na=c*[0,1,1]; na/=np.linalg.norm(na,axis=1)[:,None]
    nb=c*[1,1,0]; nb/=np.linalg.norm(nb,axis=1)[:,None]
    ea,eb=-sa*na,-sb*nb
    ang=np.degrees(np.arccos(np.clip((ea*eb).sum(1),-1,1)))
    w=1
    for lam in np.linspace(0,1,41):
        e=(1-lam)*ea+lam*eb; e/=np.linalg.norm(e,axis=1)[:,None]
        w=min(w,(1-r*(kv*e).sum(1))[9:-9].min())
    return w, ang.min(), ang.max()
for r in (0.5,1,2,2.5,2.8,3.0,3.2,3.3,3.4,3.45,3.49):
    print("cross-hole 10/3 r=",r,"fold margin, arc angle min/max:",marg(10,3,r,-1,+1))
for r in (0.5,0.7,0.74,):
    print("hole 8.5 in 10, r=",r,marg(10,8.5,r,-1,+1))
