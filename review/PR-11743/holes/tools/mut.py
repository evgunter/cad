from st import *
import random
def fitc(X,p=3):
    """clamped cubic through X at chord params (dense solve)"""
    n=len(X); d=np.r_[0,np.cumsum(np.linalg.norm(np.diff(X,axis=0),axis=1))]; u=d/d[-1]
    U=np.r_[np.zeros(p+1),[u[j:j+p].mean() for j in range(1,n-p)],np.ones(p+1)]
    return p,U,np.linalg.solve(basis(p,U,u)[0],X),np.ones(n)
def num(x): return repr(float(x)).upper() if "e" in repr(float(x)) else repr(float(x))
def putcurve(f,ec,c):
    """state edge ec on the spline c, as a new curve record of its own"""
    p,U,P,w=c[:4]; n=max(f.r)+1; ids=[]
    for q in P: f.r[n]="CARTESIAN_POINT('',("+",".join(num(x) for x in q)+"))"; ids.append(n); n+=1
    k,m=np.unique(U,return_counts=True)
    f.r[n]=f"B_SPLINE_CURVE_WITH_KNOTS('',{p},({','.join('#%d'%i for i in ids)}),.UNSPECIFIED.,.F.,.F.,({','.join(map(str,m))}),({','.join(num(x) for x in k)}),.UNSPECIFIED.)"
    a=args(f.r[ec]); f.r[ec]=f"EDGE_CURVE('',{a[1]},{a[2]},#{n},.T.)"; return n
def movev(f,v,p):
    n=max(f.r)+1; f.r[n]="CARTESIAN_POINT('',("+",".join(num(x) for x in p)+"))"; f.r[v]=f"VERTEX_POINT('',#{n})"
def save(f,p): dump(p,f.h,f.r,f.f); return p
def unc(f,val):
    for i in f.r:
        if "UNCERTAINTY_MEASURE_WITH_UNIT" in f.r[i]: f.r[i]=re.sub(r"LENGTH_MEASURE\([^)]*\)",f"LENGTH_MEASURE({num(val)})",f.r[i])
def eps(f):
    for i in f.r:
        m=re.search(r"UNCERTAINTY_MEASURE_WITH_UNIT\s*\(\s*LENGTH_MEASURE\(([^)]*)\)",f.r[i])
        if m: return float(m[1])
def digits(f,n):
    for i in f.r:
        f.r[i]=re.sub(r"-?\d+\.\d*(?:[Ee][+-]?\d+)?",lambda m:num(float("%.*e"%(n-1,float(m[0])))),f.r[i])
def shuffle(f,seed):
    R=random.Random(seed); k=list(f.r); q=k[:]; R.shuffle(q); mp=dict(zip(k,q)); items=[(mp[i],re.sub(r"#(\d+)",lambda m:"#%d"%mp[int(m[1])],v)) for i,v in f.r.items()]
    R.shuffle(items); f.r=dict(items)
    for i in f.r:
        if f.kind(i) in("CLOSED_SHELL",):
            a=args(f.r[i]); L=lst(a[1]); R.shuffle(L); f.r[i]=f"CLOSED_SHELL('',({','.join(L)}))"
        if f.kind(i)=="EDGE_LOOP":
            L=lst(args(f.r[i])[1]); j=R.randrange(len(L)); f.r[i]=f"EDGE_LOOP('',({','.join(L[j:]+L[:j])}))"
def wall_edges(f,both=("N",)):
    """edges on a spline curve between a spline wall and a round surface"""
    A=f.adj(); out=[]
    for e in f.edges():
        a=args(f.r[e]); c=f.spline(f.curve3(ref(a[3])))
        if c is None or len(A[e])<2: continue
        k=["N" if "B_SPLINE_SURFACE" in f.r[s] else f.kind(s) for _,s in A[e]]
        if A[e][0][1]==A[e][1][1]: continue
        if k.count("N")==1 and any("CYL" in x or "CON" in x or "TOR" in x or "SPH" in x for x in k): out.append(e)
    return out
def span(f,e):
    a=args(f.r[e]); c=f.spline(f.curve3(ref(a[3]))); lo,hi=dom(c)
    if a[1]==a[2]: return c,lo,hi,True
    s,t=cfoot(c,f.vert(ref(a[1])))[0],cfoot(c,f.vert(ref(a[2])))[0]
    return c,s,t,False
def grad(S,X,h=None):
    """unit direction away from surface at X (surface-signed) by finite projection"""
    if S[0]!="N":
        _,o,z,r=S; g=[]
        h=1e-6
        def sg(X):
            d=X-o;q=d@z;rho=np.linalg.norm(d-q[:,None]*z,axis=1)
            return {"PLANE":q,"CYLINDRICAL_SURFACE":rho-(r+[0])[0],"SPHERICAL_SURFACE":np.linalg.norm(d,axis=1)-(r+[0])[0],"TOROIDAL_SURFACE":np.hypot(rho-(r+[0])[0],q)-(r+[0,0])[1],"CONICAL_SURFACE":(rho-(r+[0])[0])*np.cos((r+[0,0])[1])-q*np.sin((r+[0,0])[1])}[S[0]]
        G=np.stack([(sg(X+h*e)-sg(X-h*e))/2/h for e in np.eye(3)],1); return G/np.linalg.norm(G,axis=1)[:,None]
    # spline: normal by nearest feet of two offsets
    _,p,q,U,V,P,W=S
    us=np.linspace(U[p],U[-p-1],41); vs=np.linspace(V[q],V[-q-1],41)
    def ev(u,v):
        A,Ad=basis(p,U,u);B,Bd=basis(q,V,v); h=lambda a,b:(np.einsum('ki,kj,ijd,ij->kd',a,b,P,W),np.einsum('ki,kj,ij->k',a,b,W))
        n,w=h(A,B);C=n/w[:,None];nu,wu=h(Ad,B);nv,wv=h(A,Bd); return C,(nu-wu[:,None]*C)/w[:,None],(nv-wv[:,None]*C)/w[:,None]
    uu,vv=np.meshgrid(us,vs,indexing="ij");G=ev(uu.ravel(),vv.ravel())[0];b=np.argmin(((X[:,None]-G[None])**2).sum(2),1);u=uu.ravel()[b].copy();v=vv.ravel()[b].copy()
    for _ in range(20):
        C,a,b=ev(u,v);d=X-C;aa=(a*a).sum(1);bb=(b*b).sum(1);ab=(a*b).sum(1);x=(a*d).sum(1);y=(b*d).sum(1);de=aa*bb-ab**2
        u=np.clip(u+(bb*x-ab*y)/de,U[p],U[-p-1]);v=np.clip(v+(aa*y-ab*x)/de,V[q],V[-q-1])
    _,a,b=ev(u,v);n=np.cross(a,b);return n/np.linalg.norm(n,axis=1)[:,None]
def read(paths,bin="head",env={}):
    """run the driver, 4 at once"""
    from concurrent.futures import ThreadPoolExecutor as T
    ex=f"/home/user/t-{bin}/release/examples/rv"
    def one(p): return subprocess.run([ex,"read",p],capture_output=True,text=True,env={**os.environ,**env}).stdout.strip()
    with T(4) as t: return list(t.map(one,paths))
