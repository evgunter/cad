import numpy as np
rng=np.random.default_rng(9599)
EPSMIN=1.973729821555834e-13
def run(lo,hi,n=200000):
    d=rng.uniform(-1,1,(n,3)); d/=np.linalg.norm(d,axis=1)[:,None]
    L=rng.uniform(lo,hi,n)
    a0=np.empty((n,3))
    for k in range(3):
        c=d[:,k]*L
        l=-1e3-np.minimum(c,0); h=1e3-np.maximum(c,0)
        a0[:,k]=rng.uniform(0,1,n)*(h-l)+l
    a1=a0+d*L[:,None]
    ua=(a1-a0); ua/=np.linalg.norm(ua,axis=1)[:,None]
    # b: its end b1 inside a at fraction f; b0 past a's far end is not needed: b0 inside too
    f1=rng.uniform(0.5,0.95,n); f0=rng.uniform(0.05,0.4,n)
    b1=a0+d*(L*f1)[:,None]; b0=a0+d*(L*f0)[:,None]
    ub=(b1-b0); ub/=np.linalg.norm(ub,axis=1)[:,None]
    s=np.einsum('ij,ij->i',b1-a0,ua)
    q=a0+ua*s[:,None]
    sb=np.einsum('ij,ij->i',q-b0,ub)
    far=np.einsum('ij,ij->i',b1-b0,ub)
    e=np.abs(far-sb)
    return (e>EPSMIN).mean(), (e>1e-12).mean(), e.max()
for lo,hi in [(1,10),(10,100),(100,300),(300,1000),(1000,3400)]:
    print(lo,hi,"frac>eps_min %.4f frac>1e-12 %.5f max %.3e"%run(lo,hi))
