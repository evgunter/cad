import numpy as np, sys, subprocess, os
L=np.longdouble
def sdist(a,c,rho,h):
    """signed distance (neg inside) of (rho>=0,h) from ellipse a,c; vectorised longdouble"""
    a,c,rho,h=[np.asarray(x,dtype=L) for x in (a,c,rho,h)]
    rho,h=np.abs(rho),np.abs(h)
    sw=a<c   # make e0>=e1
    e0=np.where(sw,c,a); e1=np.where(sw,a,c)
    y0=np.where(sw,h,rho); y1=np.where(sw,rho,h)
    r0=(e0/e1)**2; z0=y0/e0; z1=y1/e1
    g=z0*z0+z1*z1-1
    # solve (r0 z0/(s+r0))^2+(z1/(s+1))^2=1 , s in [z1-1, ...]
    s=np.maximum(z1-1,r0*z0-r0)
    s=np.where(z1==0,np.maximum(s,-1+L(1e-30)),s)
    s=np.maximum(s,L(-1)+L(1e-30))
    for _ in range(80):
        n0=r0*z0/(s+r0); n1=z1/(s+1)
        F=n0*n0+n1*n1-1
        dF=-2*(n0*n0/(s+r0)+n1*n1/(s+1))
        st=np.where((dF<0)&(F>0),-F/np.where(dF<0,dF,-1),0)
        s=s+st
        if np.all(np.abs(st)<=1e-20*np.abs(1+s)): break
    x0=r0*y0/(s+r0); x1=y1/(s+1)
    d=np.sqrt((x0-y0)**2+(x1-y1)**2)
    # degenerate y1 ~0 inside: foot at x0=e0^2 y0/(e0^2-e1^2)
    num=e0*y0; den=(e0-e1)*(e0+e1)
    q=np.where(den>0,num/np.where(den>0,den,1),2)
    deg=(y1<=1e-25*e1)&(q<1)
    xx0=e0*q; xx1=e1*np.sqrt(np.maximum(1-q*q,0))
    d2=np.sqrt((xx0-y0)**2+xx1**2)
    d2b=np.where(y1<=1e-25*e1,np.abs(e0-y0),d)
    d=np.where(deg,d2,np.where(y1<=1e-25*e1,d2b,d))
    return np.where(g<0,-d,d)
def lineread(a,c,o,ax,q,d):
    """min signed distance over the line, and exact roots (or nan)"""
    a=np.asarray(a,L);c=np.asarray(c,L);o,ax,q,d=[np.asarray(x,L) for x in (o,ax,q,d)]
    ax=ax/np.sqrt((ax*ax).sum(1))[:,None]
    w=q-o
    dh=(d*ax).sum(1); wh=(w*ax).sum(1)
    dp=d-ax*dh[:,None]; wp=w-ax*wh[:,None]
    A=(dp*dp).sum(1)/a**2+dh**2/c**2
    tv=-((dp*wp).sum(1)/a**2+dh*wh/c**2)/A
    # recentre at image vertex for accuracy
    wp=wp+dp*tv[:,None]; wh=wh+dh*tv
    dn=np.sqrt((d*d).sum(1))
    C=(wp*wp).sum(1)/a**2+wh**2/c**2-1
    B=(dp*wp).sum(1)/a**2+dh*wh/c**2
    disc=B*B-A*C
    sq=np.sqrt(np.where(disc>0,disc,np.nan)); r1=tv+(-B-sq)/A; r2=tv+(-B+sq)/A
    def f(t):
        P=wp+dp*t[:,None]; H=wh+dh*t
        return sdist(a,c,np.sqrt((P*P).sum(1)),H)
    M=np.maximum(a,c)
    lo=-3*M/dn; hi=3*M/dn
    gr=(np.sqrt(L(5))-1)/2
    for _ in range(170):
        m1=lo+(hi-lo)*(1-gr); m2=lo+(hi-lo)*gr
        s=f(m1)<f(m2)
        hi=np.where(s,m2,hi); lo=np.where(s,lo,m1)
    v=np.minimum(f((lo+hi)/2),f(L(0)*lo))
    return v,r1,r2,tv
def run(binary,test,rows,eps,tag):
    S='/tmp/claude-0/s/931986972901/scratchpad/n4/w/'
    open(S+tag+'.in','w').write('\n'.join(rows)+'\n')
    e=dict(os.environ,N4_IN=S+tag+'.in',N4_OUT=S+tag+'.out',CAD_TOLERANCE_EPS=repr(eps))
    r=subprocess.run([binary,'--exact',test,'--test-threads=1'],env=e,capture_output=True,text=True,cwd=os.path.expanduser('~/.local/share/cad-work/ovoid/rev-n4/crates/sweep'))
    if r.returncode: print(r.stdout[-2000:],r.stderr[-2000:])
    return open(S+tag+'.out').read().splitlines()
def fr(x): return ' '.join(repr(float(t)) for t in x)
