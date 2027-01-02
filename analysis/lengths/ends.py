# Which end of offset(b, from a) is 0 at a touch. Carriers sampled densely about the touch.
import numpy as np
t=np.linspace(0,2*np.pi,7201)
z=np.linspace(-1,1,5)
def cyl(c,r):
    T,Z=np.meshgrid(t,z)
    return np.stack([c+r*np.cos(T),r*np.sin(T),Z],-1).reshape(-1,3)
ph=np.linspace(0,np.pi,361)
th=np.linspace(0,2*np.pi,721)
def sph(c,r):
    P,T=np.meshgrid(ph,th)
    return np.stack([c+r*np.sin(P)*np.cos(T),r*np.sin(P)*np.sin(T),r*np.cos(P)],-1).reshape(-1,3)
def pl(x):
    g=np.linspace(-1,1,41)
    Y,Z=np.meshgrid(g,g)
    return np.stack([np.full_like(Y,x),Y,Z],-1).reshape(-1,3)
def s(q,a):
    k,c,r,sg=a
    if k=='p':
        return sg*(q[:,0]-c)
    d=np.hypot(q[:,0]-c,q[:,1]) if k=='c' else np.linalg.norm(q-[c,0,0],axis=1)
    return sg*(d-r)
def pts(a):
    return {'c':cyl,'s':sph}[a[0]](a[1],a[2]) if a[0]!='p' else pl(a[1])
def end(b,a):
    v=s(pts(b),a)
    e=[n for n,x in(('min',v.min()),('max',v.max())) if abs(x)<1e-9]
    return '='.join(e) or '-'
def w(x):
    return 'convex' if x>0 else 'hollow'
def row(name,a,b):
    print(f"{name:52} b from a: {end(b,a):8} a from b: {end(a,b)}")
for k1,k2 in(('c','c'),('s','s'),('c','s'),('s','c')):
    n={'c':'cyl','s':'sph'}
    m=n[k1]+'/'+n[k2]
    for sa in(1,-1):
        for sb in(1,-1):
            row(f"{m} side by side, {w(sa)}, {w(sb)}",(k1,0,.6,sa),(k2,.9,.3,sb))
            row(f"{m} 2nd nested in 1st, {w(sa)}, {w(sb)}",(k1,0,.6,sa),(k2,.3,.3,sb))
            row(f"{m} one radius, coaxial, {w(sa)}, {w(sb)}",(k1,0,.5,sa),(k2,0,.5,sb))
for k in'cs':
    for sa in(1,-1):
        for sb in(1,-1):
            row(f"plane/{k}, plane out {sa}, round {sb}",('p',0,0,sa),(k,.3,.3,sb))
