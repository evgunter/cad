import sys, math
try:
    import numpy as np
except ImportError:
    sys.exit("no numpy")
L=np.longdouble
seed=int(sys.argv[1]); rng=np.random.default_rng(seed)
N=6000; V=np.linspace(0,2*np.pi,721,dtype=L)
def nrm(x): return x/np.sqrt((x*x).sum(-1,keepdims=True))
def oval(c,ax,u,R,r,d,v):
    rho=R+r*np.cos(v); f=np.sqrt((rho-d)*(rho+d)); m=np.cross(ax,u)
    return c+u*d+m*f[:,None]+ax*(r*np.sin(v))[:,None]
def part(a,b,s):
    c,ax,u,R,r,d=a; C,AX,U,Q,q,e=b
    AX=AX*s
    least=lambda M,m,d: np.sqrt((M-m)**2-d*d)
    most=np.sqrt((R+r)**2-d*d); n=lambda x: np.sqrt((x*x).sum())
    m=np.cross(ax,u)-np.cross(AX*s,U)
    sq=(abs(R-Q)+abs(r-q))*(R+r+Q+q)+(abs(d)+abs(e))*abs(abs(d)-abs(e))
    return n((c+u*d)-(C+U*e))+n(m)*most+sq/(least(R,r,d)+least(Q,q,e))+n(ax*r-AX*q)
worst=0; bad=0; cnt=0; tight=[]
for i in range(N):
    eps=L(rng.choice([1e-6,1e-9,1.37e-12]))
    R,r=[(2,1),(2,.02),(1.05,1),(30,4),(1+2e-5,1)][rng.integers(5)]; R=L(R);r=L(r)
    k=rng.integers(6); hole=R-r
    if k==0: d=hole*(1-L(10)**L(rng.uniform(-9,-1)))
    elif k==1: d=hole-20*eps*L(rng.uniform(1,1e3)) if hole>1e5*eps else hole*L(.9)
    elif k==2: d=20*eps*L(rng.uniform(1,10))
    else: d=hole*L(rng.uniform(.02,.98))
    if rng.random()<.5: d=-d
    ax=nrm(rng.normal(size=3).astype(L)); u=nrm(np.cross(ax,rng.normal(size=3).astype(L)))
    c=rng.normal(size=3).astype(L)
    by=eps*L(10)**L(rng.uniform(-3,1.3)); g=lambda n=None: rng.uniform(-1,1,n).astype(L)*by if n else L(rng.uniform(-1,1))*by
    on=rng.random(5)<.6
    A2=nrm(ax+g(3)*on[0]); U2=u+g(3)*on[0]; U2=nrm(U2-A2*(U2*A2).sum())
    b=(c+g(3)*on[1],A2,U2,R+g()*on[2],r+g()*on[3],d+g()*on[4])
    if rng.random()<.3: b=b[:3]+(b[3],r-(b[3]-R),b[5])
    s=1
    if rng.random()<.5: s=-1; b=(b[0],-b[1],-b[2],b[3],b[4],-b[5])
    if abs(b[5])>=b[3]-b[4]: continue
    a=(c,ax,u,R,r,d)
    p=part(a,b,s)
    # v clustered near pi too
    v=np.concatenate([V,L(np.pi)+np.logspace(-8,0,60).astype(L)])
    D=oval(*a,v)-oval(*b,s*v); t=np.sqrt((D*D).sum(-1)).max()
    cnt+=1
    if p>0: tight.append(float(t/p))
    if t>p+L(1e-17): bad+=1; print("BAD",float(t),float(p),k)
print("seed",seed,"pairs",cnt,"bad",bad,"true/bound max %.4f median %.4f"%(max(tight),sorted(tight)[len(tight)//2]))
