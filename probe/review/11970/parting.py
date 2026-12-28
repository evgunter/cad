# forms::parting ported step for step to f64, against the exact extremes of a - b.
import numpy as np, random
from fractions import Fraction
rng=random.Random(int(__import__('sys').argv[1]) if len(__import__('sys').argv)>1 else 1)
def cross(a,b): return np.array([a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]])
def polar(A,B,n):
    ax,ay,az=A.T; bx,by,bz=B.T
    return 0.5*(np.dot(cross(ay,bz)+cross(by,az),n)*n[0]+np.dot(cross(az,bx)+cross(bz,ax),n)*n[1]+np.dot(cross(ax,by)+cross(bx,ay),n)*n[2])
def trace(A,n): return A[0,0]+A[1,1]+A[2,2]-np.dot(A[:,0]*n[0]+A[:,1]*n[1]+A[:,2]*n[2],n)
def frame():
    n=np.array([rng.gauss(0,1) for _ in range(3)]); n/=np.linalg.norm(n)
    u=cross(n,[1,0,0] if abs(n[0])<.6 else [0,1,0]); u/=np.linalg.norm(u); return n,u,cross(n,u)
def rod(n,u,v,t,k):  # cylinder of bend k along the normal, axis at t: implicit hessian 2(I - aa'), gradient 2r n
    a=u*np.cos(t)+v*np.sin(t); H=2*(np.eye(3)-np.outer(a,a)); r=1/k; return H, -1.0/np.dot(-2*r*n,n)
def ball(n,u,v,t,k): return 2*np.eye(3), -1.0/np.dot(-2/k*n,n)
def read(a,b,n,arm):
    (A,ka),(B,kb)=a,b
    mean=(ka*trace(A,n)-kb*trace(B,n))*.5
    product=ka**2*polar(A,A,n)-ka*kb*polar(A,B,n)*2+kb**2*polar(B,B,n)
    u=cross(n,[1,0,0] if abs(n[0])<.6 else [0,1,0]); u/=np.linalg.norm(u); v=cross(n,u)
    al=lambda x,y: ka*np.dot(x,A@y)-kb*np.dot(x,B@y)
    lean,uv=(al(u,u)-al(v,v))*.5, al(u,v); sw=np.sqrt(lean**2+uv**2)
    up=mean>=0; far=mean+sw if up else mean-sw
    m=lambda q:q*arm*arm/2
    if abs(m(far))<=1e-9: near=2*mean-far
    else: near=product/far
    return (far,near) , (m(far),m(near)), m(2*mean-far)
def sign(x): return 'Z' if abs(x)<=1e-9 else ('in-band' if abs(x)<1e-8 else ('+' if x>0 else '-'))
for R in [1,10,100,1000]:
  for rel in [1e-3,1e-5,1e-6,1e-7,3e-8]:
    from collections import Counter
    c=Counter(); d=Counter()
    for _ in range(300):
        n,u,v=frame(); t=rng.random()*3; k=1/R
        k2=k*(1+rel)
        far,ms,diff=read(rod(n,u,v,t,k2),rod(n,u,v,t,k),n,R)
        if sign(ms[0]) in ('Z','in-band'): c['far '+sign(ms[0])]+=1; continue
        c['near '+sign(ms[1])]+=1; d['by difference '+sign(diff)]+=1
    print(f'rods along one ruling R {R} rel {rel}: truth near Z; farther margin {rel*R/2:.1e}', dict(c), dict(d))
print('--- two rods of one radius, axes turned by d: truth is Cross, extremes +-sin(d)/R')
for R in [1,10,100,1000]:
  for d_ in [1e-3,1e-5,1e-6,1e-7,3e-8,1e-8]:
    from collections import Counter
    c=Counter(); dd=Counter()
    for _ in range(300):
        n,u,v=frame(); t=rng.random()*3; k=1/R
        far,ms,diff=read(rod(n,u,v,t+d_,k),rod(n,u,v,t,k),n,R)
        c[sign(ms[0])+'/'+sign(ms[1])]+=1; dd[sign(diff)]+=1
    print(f'R {R} d {d_}: true margins +-{R*np.sin(d_)/2:.1e}  far/near:', dict(c), ' by difference:', dict(dd))
