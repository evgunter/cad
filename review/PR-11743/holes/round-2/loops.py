"""False prints of whole loops, on one loop and on every loop of a body. u = stated uncertainty 1e-6.
usage: loops.py native.step bin"""
from mut import *
src,binn=sys.argv[1:3]; U=float(os.environ.get("LU","1e-6")); b=os.path.basename(src)[:-5]; out=os.path.expanduser("~/w/loops"); os.makedirs(out,exist_ok=True)
f0=F(src); A=f0.adj(); L=[e for e in wall_edges(f0) if args(f0.r[e])[1]==args(f0.r[e])[2]]
def geo(e):
    c,s,t,_=span(f0,e); ts=np.linspace(s,t,4001); X=cev(c,ts)[0]; l=np.r_[0,np.cumsum(np.linalg.norm(np.diff(X,axis=0),axis=1))]
    S1,S2=[f0.surf(x) for _,x in A[e]]
    at=lambda q:cev(c,np.interp(np.asarray(q),l,ts))[0]
    def leave(X):
        n1,n2=grad(S1,X),grad(S2,X); return (n1+n2)/(1+(n1*n2).sum(1,keepdims=True))
    T=lambda q:cev(c,np.interp(np.atleast_1d(q),l,ts))[1]/np.linalg.norm(cev(c,np.interp(np.atleast_1d(q),l,ts))[1],axis=1)[:,None]
    return at,l[-1],leave,T
def fitu(u,X,p=3):
    n=len(X); u=(u-u[0])/(u[-1]-u[0]); K=np.r_[np.zeros(p+1),[u[j:j+p].mean() for j in range(1,n-p)],np.ones(p+1)]
    return p,K,np.linalg.solve(basis(p,K,u)[0],X),np.ones(n)
def mesh(W,spots,D,end=None):
    """a mesh of [0,W] (to end) graded down to D/6 about each spot"""
    end=end or W; q=[0.]
    while q[-1]<end:
        d=min([abs(q[-1]-s) for s in spots] or [W]); q.append(q[-1]+min(W/250,max(D/6,(d-5*D)/6 if d>5*D else D/6)))
    q[-1]=end; 
    if q[-1]-q[-2]<D/20: del q[-2]
    return np.array(q)
def path(e,kind,k):
    at0,W,leave,T=geo(e); B=float(os.environ.get('BASE','0')); D=k*U; m=.4*W; sh=lambda q:np.where(abs(q%W/W-.4)<.2,np.cos(np.pi*(q%W/W-.4)/.4)**2,0)
    def at(q):
        q=np.asarray(q,float); X=at0(np.clip(np.where(q>W,q-W,q),0,W)); return X+(B*U*sh(q))[:,None]*leave(X) if B else X
    def backs(u,s):  # share running back by D about s
        f=lambda S:u-S*D*np.sin(2*np.pi*(u-s)/(4*D))*np.where(abs(u-s)<4*D,np.cos(np.pi*(u-s)/(8*D))**2,0)
        fall=lambda q:(np.maximum.accumulate(q)-q).max(); lo,hi=.2,6
        for _ in range(40):
            S=(lo+hi)/2; lo,hi=(S,hi) if fall(f(S))<D else (lo,S)
        return f(S)-u
    g=np.linspace(0,W,301)
    if kind=="same": return fitu(g,at(g))
    if kind=="wave": X=at(g); return fitu(g,X+(D*np.sin(9*np.pi*g/W))[:,None]*leave(X))
    if kind=="bump": X=at(g); return fitu(g,X+(D*np.where(abs(g/W-.4)<.1,np.cos(np.pi*(g/W-.4)/.2)**2,0))[:,None]*leave(X))
    if kind in("back","repeat"):
        S=[m] if kind=="back" else [m,.5*W,.7*W]; u=mesh(W,S,D); return fitu(u,at(u+sum(backs(u,s) for s in S)))
    if kind=="past": u=mesh(W,[W],D,W+4*D); v=np.maximum(u-W,0); return fitu(u,at(np.minimum(u,W)+v*(1-v/(4*D))))
    if kind=="over": u=np.linspace(0,W+D,301); return fitu(u,at(u))
    if kind=="short": u=np.linspace(0,W-D,301); return fitu(u,at(u))
    if kind=="skip":
        lo,hi=0,.3*W
        def cut(q,h): A=at([m,m+h]); w=((q-m)/h)[:,None]; return A[0]*(1-w)+A[1]*w
        for _ in range(40):
            h=(lo+hi)/2; q=np.linspace(m,m+h,41); lo,hi=(h,hi) if np.linalg.norm(cut(q,h)-at(q),axis=1).max()<D else (lo,h)
        u=mesh(W,[m,m+h],min(h/20,W/300)); X=at(u); w=(u>=m)&(u<=m+h); X[w]=cut(u[w],h); return fitu(u,X)
    if kind=="twice": u=np.linspace(0,2*W,601); return fitu(u,at(np.where(u>W,u-W,u)))
    if kind=="thereback": u=np.linspace(0,1,701); return fitu(u,at(W*(.5-.5*np.cos(3*np.pi*u))))
    if kind=="nothing": u=np.linspace(0,1,401); return fitu(u,at(W*.25*(1-np.cos(2*np.pi*u))))
    if kind=="reverse": return fitu(g,at(g[::-1]))
jobs=[]
sets=[("one",L[:1])]+([("both",L)] if len(L)>1 else [])
for tag,es in sets:
    for kind,k in [("same",0)]+[(q,k) for q in("wave","bump","back","repeat","past","over","short","skip") for k in(.5,1.5,3,10)]+[(q,0) for q in("twice","thereback","nothing","reverse")]:
        f=F(src); unc(f,U)
        for e in es: putcurve(f,e,path(e,kind,k))
        jobs.append((f"{tag} {kind}{k or ''}",save(f,f"{out}/{b}-{tag}-{kind}{k or ''}-{os.environ.get("BASE","0")}-{binn}.step")))
from concurrent.futures import ThreadPoolExecutor as TP
def one(j):
    q=subprocess.run([os.path.expanduser("~/bin/"+binn),"read",j[1]],capture_output=True,text=True,env={**os.environ,"NOVOL":"1"}).stdout.strip().split("\t")
    x=" ".join(q[3:])[:150]
    if q[0]=="OK": z=judge(j[1]+".back",src); x=q[2]+f" pol={z['pol']:.1e} vert={z['vert']:.1e} offsurf={z['offsurf']:.1e} n={z['edges']}"
    return f"{b} B{os.environ.get('BASE','0')} {j[0]} {q[0]} {x}"
with TP(int(os.environ.get("J","4"))) as t:
    for r in t.map(one,jobs): print(r,flush=True)
