import numpy as np
exec(open('sim.py').read().split("for name,V in solids()")[0].split("def run(")[0])
rng=np.random.default_rng(5)
def null(E): 
    U,s,Vt=np.linalg.svd(E); r=(s>1e-10*s[0]).sum(); return Vt[r:].T, np.linalg.pinv(E,rcond=1e-10)
def setup(N,P,pv,fs):
    """planes n,P printed; vertices pv printed; returns rows for plane moves (scalars) and vertex moves (3-vectors) over free params"""
    nf,nv=len(fs),len(pv); c=[pv[list(f)].mean(0) for f in fs]; B=[]
    for n in N:
        u=np.cross(n,[1,0,0] if abs(n[0])<.7 else [0,1,0]);u/=np.linalg.norm(u);B.append((u,np.cross(n,u)))
    inc=[(i,v) for i,f in enumerate(fs) for v in f]; d=np.array([N[i]@(pv[v]-P[i]) for i,v in inc])
    M=np.zeros((len(inc),3*nf+3*nv)); E=np.zeros_like(M)
    for r,(i,v) in enumerate(inc):
        M[r,3*i:3*i+3]=[B[i][0]@(pv[v]-c[i]),B[i][1]@(pv[v]-c[i]),1]
        E[r]=-M[r]; E[r,3*nf+3*v:3*nf+3*v+3]=N[i]
    Z,Ep=null(E); x0=Ep@(-d); W=np.zeros((3*nv,3*nf+3*nv)); W[:,3*nf:]=np.eye(3*nv)
    return d,M,W,Z,x0
def least(M,W,Z,x0,lam=0.):           # rule 2: least plane move (vertex weight lam)
    A=np.vstack([M@Z,np.sqrt(lam)*W@Z+0]); b=-np.concatenate([M@x0,np.sqrt(lam)*W@x0]); return x0+Z@np.linalg.lstsq(A,b,rcond=1e-12)[0]
def size(x,M,W): return abs(M@x).max(), np.linalg.norm((W@x).reshape(-1,3),axis=1).max()
def minimax(M,W,Z,x0,it=60):         # least possible max(plane move, vertex move); returns value reached and a proved lower bound
    nm=len(M);nv=W.shape[0]//3; w=np.ones(nm+nv)/(nm+nv); best=np.inf;low=0
    A=np.vstack([M,W])@Z; b=-np.vstack([M,W])@x0
    for _ in range(it):
        s=np.sqrt(np.concatenate([w[:nm],np.repeat(w[nm:],3)])); y=np.linalg.lstsq(A*s[:,None],b*s,rcond=1e-13)[0]
        r=A@y-b; q=np.concatenate([abs(r[:nm]),np.linalg.norm(r[nm:].reshape(-1,3),axis=1)])
        low=max(low,np.sqrt((w*q*q).sum())); best=min(best,q.max()); w=w*q; w/=w.sum()
    return best,low
def held(M,W,Z,x0,u):  # V: least sum of squares of plane moves with every vertex within u of its print
    nv=W.shape[0]//3; lam=np.zeros(nv); MZ=M@Z; WZ=W@Z
    lam[:]=1e-6
    for _ in range(300):
        s=np.sqrt(np.repeat(lam,3)); A=np.vstack([MZ,WZ*s[:,None]]); b=-np.concatenate([M@x0,(W@x0)*s]); x=x0+Z@np.linalg.lstsq(A,b,rcond=1e-13)[0]
        v=np.linalg.norm((W@x).reshape(-1,3),axis=1)/u; lam=np.clip(lam*np.clip(v,.2,3)**1.0,1e-9,1e9)
        if v.max()<=1.01 and _>20: break
    return size(x,M,W)
def cap(k,th):   # k-gon top, facets leaning th all round, flat base: every top corner on three planes th apart
    a=np.arange(k)*2*np.pi/k; r=1;h=.3
    N=[np.array([0,0,1.])]+[np.array([np.sin(th)*np.cos(t),np.sin(th)*np.sin(t),np.cos(th)]) for t in a+np.pi/k]+[np.array([0,0,-1.])]
    top=np.array([[r*np.cos(t),r*np.sin(t),0] for t in a]); ap=np.cos(np.pi/k); R=(ap+h/np.tan(th)*1)/ap if False else 1+ .05/np.tan(th)/ap
    bot=top*[R,R,0]+[0,0,-.05]
    V=np.vstack([top,bot]); fs=[tuple(range(k))]+[(j,(j+1)%k,k+j,k+(j+1)%k) for j in range(k)]+[tuple(range(k,2*k))]
    for i,f in enumerate(fs): assert abs(N[i]@(V[list(f)]-V[f[0]]).T).max()<1e-9
    return V,N,fs
def wedges(th):  # two wedges on one wall and one corner line: middle plane, wall, two slanted walls th from each other, top, bottom, end
    # corner on wall y=0, middle z=0, slanted walls through the line x=0,z=0..  lower/upper lean differently
    n=lambda v:np.array(v,float)/np.linalg.norm(v)
    V=[];P3=lambda A,o:np.linalg.solve(np.array(A),np.array(o))
    wall=(n([0,-1,0]),0.);mid=(n([0,0,1]),0.);e=(n([1,0,0]),1.)
    lo=(n([-.5,1,0.]),0.); up=(n([-.5*np.cos(th)-0*.1,1,np.tan(th)]),0.)
    bot=(n([0,0,-1]),.6);top=(n([0,0,1]),.5)
    PL=[wall,lo,up,mid,bot,top,e]
    tri=[(0,1,2,3),(0,1,4),(0,2,5),(0,4,6),(0,5,6),(1,4,6),(2,5,6),(1,2,3,6)]
    return PL,tri
def draw(V,N,fs,mode,dig):
    R=rot(); t=rng.uniform(-1,1,3); V=V@R.T+t; N=[R@n for n in N]; u=10.**(-dig+1)   # last digit of a number in 1..10
    if mode!='loose':     # rounded from an exact solid, last digit declared
        g=u if mode=='round' else u/100; r=lambda x:np.round(np.asarray(x)/g)*g; q=lambda x:np.round(np.asarray(x)/g*10)*g/10
        Nn=[q(n) for n in N]; Nn=[n/np.linalg.norm(n) for n in Nn]; return Nn,[r(V[f[0]]) for f in fs],r(V),u
    # writer whose own vertices are only near their surfaces: full print, vertex anywhere within u of its first three
    pv=V.copy()
    at={v:[i for i,f in enumerate(fs) if v in f] for v in range(len(V))}
    for v,I in at.items():
        while True:
            d=rng.uniform(-u,u,len(I)); x=np.linalg.lstsq(np.array([N[i] for i in I]),d,rcond=None)[0]
            if all(abs(N[i]@x)<=u for i in I): break
        pv[v]=V[v]+x
    return N,[V[f[0]] for f in fs],pv,u
def report(name,V,N,fs,modes=('round','fine','loose'),n=20):
    for mode in modes:
        H=[];act=0;v0=[];need=[];low=[];sm=[]
        for _ in range(n):
            a=draw(V,N,fs,mode,7); d,M,W,Z,x0=setup(a[0],a[1],a[2],fs); u=a[3]
            x=least(M,W,Z,x0); pm,vm=size(x,M,W); v0.append(vm/u);sm.append(pm/u); act+=vm>u
            b,l=minimax(M,W,Z,x0); H.append(held(M,W,Z,x0,u)[0]/u) if b<u<vm else None; need.append(b/u); low.append(l/u)
        print(f'{name:26s}{mode:6s} active {act}/{n}; corner off print med {np.median(v0):.1f} max {max(v0):.0f} u, planes then {max(sm):.2f}; V: least achievable max move med {np.median(need):.2f} max {max(need):.2f} u; proved impossible {sum(q>1 for q in low)}/{n}; where held, planes move med {np.median(H) if H else 0:.2f} max {max(H) if H else 0:.2f} u')
for th in (.3,.12,.05,.02):
    for k in (4,8): V,N,fs=cap(k,th); report(f'cap {k} sides th={th}',V,N,fs)
for name,V in solids().items():
    F=faces_of(V); report(name,V,[F[f] for f in F],list(F))
