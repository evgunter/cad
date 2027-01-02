"""STEP text tool: parse, evaluate, mutate, and judge without the kernel."""
import re, sys, os, subprocess, numpy as np
REC=re.compile(r"#(\d+)\s*=\s*(.*?);\s*(?=#|ENDSEC)",re.S)
def load(p):
    t=open(p).read(); i=t.index("DATA;")+5; j=t.index("ENDSEC;",i)
    return t[:i],{int(a):" ".join(b.split()) for a,b in REC.findall(t[i:j+7])},t[j:]
def dump(p,h,r,f): open(p,"w").write(h+"\n"+"\n".join(f"#{k}={v};" for k,v in r.items())+"\n"+f)
def split(s):
    out=[];d=0;c="";q=False
    for ch in s:
        if ch=="'": q=not q
        if not q:
            if ch=="(":d+=1
            if ch==")":d-=1
            if ch==","and d==0: out.append(c.strip());c="";continue
        c+=ch
    out.append(c.strip()); return out
def args(rec,name=None):
    if name:
        m=re.search(r"\b"+name+r"\s*\(",rec); i=m.end();
    else: i=rec.index("(")+1
    d=1;j=i
    while d: d+={"(":1,")":-1}.get(rec[j],0); j+=1
    return split(rec[i:j-1])
def lst(s): return split(s.strip()[1:-1])
def ref(s): return int(s.strip()[1:])
class F:
    def __init__(s,p): s.path=p; s.h,s.r,s.f=load(p)
    def kind(s,i): return s.r[i].split("(")[0].strip()
    def pt(s,i): return np.array([float(x) for x in lst(args(s.r[i])[1])])
    def vert(s,i): return s.pt(ref(args(s.r[i])[1]))
    def edges(s): return [i for i in s.r if s.kind(i)=="EDGE_CURVE"]
    def curve3(s,i):
        k=s.kind(i)
        if k in("SURFACE_CURVE","SEAM_CURVE","INTERSECTION_CURVE"): return s.curve3(ref(args(s.r[i])[1]))
        return i
    def spline(s,i):
        r=s.r[i]
        if "B_SPLINE_CURVE" not in r: return None
        if s.kind(i)=="B_SPLINE_CURVE_WITH_KNOTS":
            a=args(r); p=int(a[1]); cp=[ref(x) for x in lst(a[2])]; m=[int(x) for x in lst(a[6])]; k=[float(x) for x in lst(a[7])]; w=np.ones(len(cp))
        else:
            a=args(r,"B_SPLINE_CURVE"); b=args(r,"B_SPLINE_CURVE_WITH_KNOTS"); p=int(a[0]); cp=[ref(x) for x in lst(a[1])]; m=[int(x) for x in lst(b[0])]; k=[float(x) for x in lst(b[1])]
            w=np.array([float(x) for x in lst(args(r,"RATIONAL_B_SPLINE_CURVE")[0])]) if "RATIONAL" in r else np.ones(len(cp))
        return p,np.repeat(k,m),np.array([s.pt(c) for c in cp]),w,cp
    def surf(s,i):
        r=s.r[i]; k=s.kind(i)
        if "B_SPLINE_SURFACE" in r:
            if k=="B_SPLINE_SURFACE_WITH_KNOTS":
                a=args(r); a=a[1:]; mu,mv,ku,kv=a[7:11]; W=None
            else:
                a=args(r,"B_SPLINE_SURFACE"); mu,mv,ku,kv=args(r,"B_SPLINE_SURFACE_WITH_KNOTS")[:4]
                W=args(r,"RATIONAL_B_SPLINE_SURFACE")[0] if "RATIONAL" in r else None
            P=np.array([[s.pt(ref(x)) for x in lst(q)] for q in lst(a[2])])
            W=np.array([[float(x) for x in lst(q)] for q in lst(W)]) if W else np.ones(P.shape[:2])
            f=lambda q,g:[g(x) for x in lst(q)]
            return ("N",int(a[0]),int(a[1]),np.repeat(f(ku,float),f(mu,int)),np.repeat(f(kv,float),f(mv,int)),P,W)
        a=args(r); ax=args(s.r[ref(a[1])]); o=s.pt(ref(ax[1])); z=s.pt(ref(ax[2])); z=z/np.linalg.norm(z)
        return (k,o,z,[float(x) for x in a[2:]])
    def adj(s):
        """edge -> list of (face id, surface id)"""
        out={}
        for f in s.r:
            if s.kind(f)!="ADVANCED_FACE": continue
            a=args(s.r[f])
            for b in lst(a[1]):
                L=ref(args(s.r[ref(b)])[1])
                if s.kind(L)!="EDGE_LOOP": continue
                for oe in lst(args(s.r[L])[1]): out.setdefault(ref(args(s.r[ref(oe)])[3]),[]).append((f,ref(a[2])))
        return out
def basis(p,U,t):
    """all basis values at array t (clamped), and derivatives"""
    n=len(U)-p-1; t=np.clip(t,U[p],U[n]); k=np.clip(np.searchsorted(U,t,"right")-1,p,n-1)
    def B(q):
        N=np.zeros((len(t),n+p)) ; N[np.arange(len(t)),k]=1
        for d in range(1,q+1):
            M=np.zeros_like(N)
            for i in range(len(U)-d-1):
                a=U[i+d]-U[i]; b=U[i+d+1]-U[i+1]
                if a>0: M[:,i]+=(t-U[i])/a*N[:,i]
                if b>0 and i+1<N.shape[1]: M[:,i]+=(U[i+d+1]-t)/b*N[:,i+1]
            N=M
        return N
    N=B(p)[:,:n]; L=B(p-1); D=np.zeros((len(t),n))
    for i in range(n):
        a=U[i+p]-U[i]; b=U[i+p+1]-U[i+1]
        if a>0: D[:,i]+=p/a*L[:,i]
        if b>0: D[:,i]-=p/b*L[:,i+1]
    return N,D
def cev(c,t):
    p,U,P,w=c[:4]; N,D=basis(p,U,np.atleast_1d(np.asarray(t,float))); W=N@w; A=(N*w)@P; C=A/W[:,None]
    return C,((D*w)@P-(D@w)[:,None]*C)/W[:,None]
def dom(c): return c[1][c[0]],c[1][len(c[1])-c[0]-1]
def cfoot(c,p,n=2000,span=None):
    lo,hi=span or dom(c); t=np.linspace(lo,hi,n); C,_=cev(c,t); t=t[np.argmin(((C-p)**2).sum(1))]
    for _ in range(30):
        C,D=cev(c,t); t=np.clip(t+((p-C[0])@D[0])/(D[0]@D[0]),lo,hi)
    return float(t),float(np.linalg.norm(cev(c,t)[0][0]-p))
def sdist(S,X):
    """distance of points X from surface S"""
    k=S[0]
    if k=="N":
        _,p,q,U,V,P,W=S; g=41
        us=np.linspace(U[p],U[-p-1],g); vs=np.linspace(V[q],V[-q-1],g)
        def ev(u,v):
            A,Ad=basis(p,U,u);B,Bd=basis(q,V,v)
            h=lambda a,b:(np.einsum('ki,kj,ijd,ij->kd',a,b,P,W),np.einsum('ki,kj,ij->k',a,b,W))
            n,w=h(A,B); C=n/w[:,None]; nu,wu=h(Ad,B); nv,wv=h(A,Bd)
            return C,(nu-wu[:,None]*C)/w[:,None],(nv-wv[:,None]*C)/w[:,None]
        uu,vv=np.meshgrid(us,vs,indexing="ij"); G=ev(uu.ravel(),vv.ravel())[0]
        best=np.argmin(((X[:,None]-G[None])**2).sum(2),1); u=uu.ravel()[best].copy(); v=vv.ravel()[best].copy()
        for _ in range(25):
            C,a,b=ev(u,v); d=X-C; aa=(a*a).sum(1);bb=(b*b).sum(1);ab=(a*b).sum(1);x=(a*d).sum(1);y=(b*d).sum(1); de=aa*bb-ab**2
            u=np.clip(u+(bb*x-ab*y)/de,U[p],U[-p-1]); v=np.clip(v+(aa*y-ab*x)/de,V[q],V[-q-1])
        return np.linalg.norm(ev(u,v)[0]-X,axis=1)
    _,o,z,r=S; d=X-o; h=d@z; rho=np.linalg.norm(d-h[:,None]*z,axis=1)
    if k=="PLANE": return abs(h)
    if k=="CYLINDRICAL_SURFACE": return abs(rho-r[0])
    if k=="SPHERICAL_SURFACE": return abs(np.linalg.norm(d,axis=1)-r[0])
    if k=="TOROIDAL_SURFACE": return abs(np.hypot(rho-r[0],h)-r[1])
    if k=="CONICAL_SURFACE": return abs((rho-r[0])*np.cos(r[1])-h*np.sin(r[1]))
    raise Exception(k)
def edge_pts(f,e,n=60):
    """points of an edge between its vertices, on its own curve"""
    a=args(f.r[e]); p,q=f.vert(ref(a[1])),f.vert(ref(a[2])); ci=f.curve3(ref(a[3])); c=f.spline(ci)
    if c is not None:
        lo,hi=dom(c); s=cfoot(c,p)[0]; t=cfoot(c,q)[0]
        if a[1]==a[2]: s,t=lo,hi
        if t>s: return cev(c,np.linspace(s,t,n))[0]
        return np.vstack([cev(c,np.linspace(s,hi,n//2))[0],cev(c,np.linspace(lo,t,n//2))[0]])
    k=f.kind(ci); b=args(f.r[ci])
    if k=="LINE": return p+np.linspace(0,1,n)[:,None]*(q-p)
    ax=args(f.r[ref(b[1])]); o=f.pt(ref(ax[1])); z=f.pt(ref(ax[2])); z/=np.linalg.norm(z); x=f.pt(ref(ax[3])); x-=x@z*z; x/=np.linalg.norm(x); y=np.cross(z,x)
    A=float(b[2]); B=float(b[3]) if k=="ELLIPSE" else A
    an=lambda p: np.arctan2((p-o)@y/B,(p-o)@x/A); s,t=an(p),an(q)
    if a[1]==a[2] : t=s+2*np.pi
    elif t<=s: t+=2*np.pi
    th=np.linspace(s,t,n)[:,None]; return o+A*np.cos(th)*x+B*np.sin(th)*y
def judge(back,native):
    """Hausdorff-ish: every sampled point of each file's edges from the other's edge set; vertices; edges off their faces."""
    B,N=F(back),F(native); eb,en=B.edges(),N.edges()
    pb=[edge_pts(B,e,41) for e in eb]; pn=[edge_pts(N,e,41) for e in en]
    def far(P,Q,G,ge):
        w=0
        for X in P:
            best=1e9
            c=X.mean(0)
            for Y,e in zip(Q,ge):
                # distance of each X point to polyline Y
                a,b=Y[:-1],Y[1:]; d=b-a; L=(d*d).sum(1); L[L==0]=1
                t=np.clip(((X[:,None]-a)*d).sum(2)/L,0,1); m=np.sqrt((((X[:,None]-(a+t[...,None]*d))**2).sum(2)).min(1)).max()
                best=min(best,m)
            w=max(w,best)
        return w
    off=0; A=B.adj()
    for e,X in zip(eb,pb):
        for _,s in A[e]: off=max(off,sdist(B.surf(s),X).max())
    vb=np.array([B.vert(i) for i in B.r if B.kind(i)=="VERTEX_POINT"]); vn=np.array([N.vert(i) for i in N.r if N.kind(i)=="VERTEX_POINT"])
    D=np.sqrt(((vb[:,None]-vn[None])**2).sum(2)); vd=max(D.min(0).max(),D.min(1).max())
    return dict(edges=(len(eb),len(en)),pol=max(far(pb,pn,N,en),far(pn,pb,B,eb)),vert=vd,offsurf=off)
