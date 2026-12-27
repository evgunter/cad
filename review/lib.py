"""Faces for the harness: drawn on the unit sphere at 40 digits, stretched, placed and rounded once."""
import struct, math, random
from mpmath import mp, mpf, matrix
mp.dps = 40
def V(*a): return tuple(mpf(x) for x in a)
def add(a,b): return tuple(x+y for x,y in zip(a,b))
def sub(a,b): return tuple(x-y for x,y in zip(a,b))
def mul(a,s): return tuple(x*s for x in a)
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def norm(a): return mp.sqrt(dot(a,a))
def unit(a): return mul(a,1/norm(a))
def sph(u,s=None,v=None):
    u=mpf(u)
    if s is None: s,c=mp.sin(v),mp.cos(v)
    else: s=mpf(s); c=mp.sqrt(1-s*s)
    return (c*mp.cos(u),c*mp.sin(u),s)
K=V(0,0,1)
def hx(x): return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def h3(v): return ' '.join(hx(x) for x in v)

class Place:
    def __init__(s,a,kappa,centre=(0,0,0),axis=(0,0,1),x=(1,0,0)):
        s.a=mpf(float(a)); s.c=mpf(float(a)*float(kappa)); s.ratio=s.c/s.a
        s.o=V(*[float(t) for t in centre]); s.k0=tuple(float(t) for t in axis); s.x0=tuple(float(t) for t in x)
        s.k=unit(V(*s.k0)); x=V(*s.x0); x=unit(sub(x,mul(s.k,dot(x,s.k)))); s.x=x; s.y=cross(s.k,x)
    def vec(s,p): # stretched offset in the world
        return add(add(mul(s.x,p[0]*s.a),mul(s.y,p[1]*s.a)),mul(s.k,p[2]*s.c))
    def pt(s,p): return add(s.o,s.vec(p))

class Arc:
    """From A to B on the unit sphere, counterclockwise about m, in the plane m.x=d; turns in full where A is B."""
    def __init__(s,A,B,m,flip=False,full=False,pert=None,cut=(0,0)):
        s.A,s.B,s.m,s.flip,s.full,s.pert,s.cut=A,B,unit(m),flip,full,pert,cut
    def stored(s,pl):
        m=s.m; d=dot(m,s.A); 
        e2=cross(K,m)
        if norm(e2)<mpf('1e-30'): e2=V(0,1,0); m=V(0,0,1 if m[2]>0 else -1)
        e2=unit(e2); e1=cross(e2,m); r=mp.sqrt(1-d*d)
        if m[2]<0 and norm(sub(m,mul(K,-1)))==0: e1=V(1,0,0); e2=cross(m,e1)
        if norm(sub(m,K))==0: e1=V(1,0,0); e2=V(0,1,0)
        ang=lambda P: mp.atan2(dot(P,e2),dot(P,e1))
        t0=ang(s.A); t1=ang(s.B)
        if s.full: t1=t0+2*mp.pi
        elif t1<=t0: t1+=2*mp.pi
        c,p,q=pl.vec(mul(m,d)),pl.vec(mul(e1,r)),pl.vec(mul(e2,r))
        if s.pert: c,p,q=s.pert(pl,c,p,q)
        t0+=s.cut[0]; t1-=s.cut[1]
        o=add(pl.o,c); long,short=norm(p),norm(q); n=cross(p,q); fwd=1
        if s.flip: # the axis the other way, the parameter back
            q=mul(q,-1); n=mul(n,-1); t0,t1=-t1,-t0; fwd=0
        if abs(long-short)<=mpf('1e-10')*long:
            return 0,o,unit(n),unit(p),long,long,t0,t1,fwd
        if long>short: return 1,o,unit(n),unit(p),long,short,t0,t1,fwd
        return 1,o,unit(n),unit(q),short,long,t0-mp.pi/2,t1-mp.pi/2,fwd
def order(kind,o,n,u,r1,r2,t0,t1,fwd):
    if kind==1 and r1<r2: r1,r2=r2,r1
    return kind,o,n,u,r1,r2,t0,t1,fwd
def line(id,pl,loops,held,along=True):
    w=[id,h3(pl.o),h3(pl.x0),h3(pl.k0),hx(pl.a),hx(pl.c),'1' if along else '0',str(len(loops))]
    for lp in loops:
        w.append(str(len(lp)))
        for a in lp:
            kind,o,n,u,r1,r2,t0,t1,fwd=order(*a.stored(pl))
            w+= [str(kind),h3(o),h3(n),h3(u),hx(r1),hx(r2),hx(t0),hx(t1),str(fwd),h3(pl.pt(a.A))]
    w.append(str(len(held))); w+=[h3(pl.pt(p)) for p in held]
    return ' '.join(w)
def reverse(loops): 
    return [[Arc(a.B,a.A,mul(a.m,-1),not a.flip,a.full,a.pert,(a.cut[1],a.cut[0])) for a in reversed(lp)] for lp in loops]
def parallel(u0,u1,s,**k):
    A,B=sph(u0,s),sph(u1,s); return Arc(A,B,K if u1>u0 else mul(K,-1),full=abs(u1-u0)>=2*math.pi-1e-12,**k)
def meridian(u,s0,s1,**k):
    # by the sine; up is counterclockwise about x cross k
    out=sph(u,0); n=cross(out,K); return Arc(sph(u,s0),sph(u,s1),n if s1>s0 else mul(n,-1),**k)
def chart(corners,**k):
    es=[]
    for (u0,s0),(u1,s1) in zip(corners,corners[1:]+corners[:1]):
        if s0==s1:
            if abs(s0)==1: continue
            es.append(parallel(u0,u1,s0,**k))
        else: es.append(meridian(u0,s0,s1,**k))
    return es
def cap(tilt,az,d,**k):
    m=sph(az,mp.cos(tilt)); m=(mp.sin(tilt)*mp.cos(az),mp.sin(tilt)*mp.sin(az),mp.cos(tilt)); 
    e2=cross(K,m); e2=unit(e2) if norm(e2)>1e-30 else V(0,1,0)
    e1=cross(e2,m); r=mp.sqrt(1-mpf(d)**2); A=add(mul(m,d),mul(e1,r))
    return [Arc(A,A,m,full=True,**k)],m
NP,SP=V(0,0,1),V(0,0,-1)
def star(rng,c0,size,n,bulge,at=None,**k):
    c0=unit(c0); t=V(1,0,0) if abs(c0[0])<0.7 else V(0,1,0); e1=unit(cross(c0,t)); e2=cross(c0,e1)
    vs=[]
    off=rng.random()*6.28
    for i in range(n):
        th=off+2*math.pi*(i+0.5*(rng.random()-0.5))/n; rho=size*(0.4+0.6*rng.random())
        vs.append(add(mul(c0,mp.cos(rho)),mul(add(mul(e1,mp.cos(th)),mul(e2,mp.sin(th))),mp.sin(rho))))
    if at is not None: vs[0]=at
    es=[]
    for A,B in zip(vs,vs[1:]+vs[:1]):
        g=unit(cross(A,B)); mid=unit(add(A,B)); b=mpf(rng.uniform(-bulge,bulge)) if rng.random()<0.8 else mpf(0)
        es.append(Arc(A,B,add(mul(g,mp.cos(b)),mul(mid,mp.sin(b))),flip=rng.random()<0.5,**k))
    return es
def inside(lp,m):
    """whether the small region left of lp holds the point m (by the angle swept about it)"""
    tot=mpf(0); t=V(1,0,0) if abs(m[0])<0.7 else V(0,1,0); e1=unit(cross(m,t)); e2=cross(m,e1)
    for a in lp:
        d=dot(a.m,a.A); r=mp.sqrt(1-d*d); f1=unit(sub(a.A,mul(a.m,d))); f2=cross(a.m,f1)
        T=2*mp.pi if a.full else mp.atan2(dot(a.B,f2),dot(a.B,f1))
        if T<=0: T+=2*mp.pi
        prev=None
        for i in range(65):
            x=add(mul(a.m,d),mul(add(mul(f1,mp.cos(T*i/64)),mul(f2,mp.sin(T*i/64))),r)); ph=mp.atan2(dot(x,e2),dot(x,e1))
            if prev is not None:
                q=ph-prev
                while q>mp.pi:q-=2*mp.pi
                while q<-mp.pi:q+=2*mp.pi
                tot+=q
            prev=ph
    return round(float(tot/(2*mp.pi)))
