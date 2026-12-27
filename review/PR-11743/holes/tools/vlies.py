"""Vertices around which a spline wall and a round surface meet: moved, and what comes in."""
from mut import *
out=os.path.expanduser("~/w/vlies"); os.makedirs(out,exist_ok=True)
jobs=[]; J=int(os.environ.get("NV","3"))
for p in sys.argv[1:]:
    b=os.path.basename(p)[:-5]; f0=F(p); A=f0.adj(); E=eps(f0); V={}
    for e in f0.edges():
        a=args(f0.r[e])
        for v in {ref(a[1]),ref(a[2])}: V.setdefault(v,[]).append(e)
    n=0
    for v,es in V.items():
        ss=sorted({x[1] for e in es for x in A[e]}); P=f0.vert(v)
        if len(ss)<3: continue
        k=["B_SPLINE" in f0.r[s] for s in ss]
        if not any(k) or not any(("CYL" in f0.r[s] or "CONIC" in f0.r[s] or "SPHER" in f0.r[s] or "TOROI" in f0.r[s]) for s in ss): continue
        G=np.array([grad(f0.surf(s),P[None])[0] for s in ss]); C=G@G.T; np.fill_diagonal(C,0); sm=abs(C).max()
        kind="smooth" if sm>1-1e-9 else "near" if sm>1-1e-3 else "plain"
        if kind=="plain" and n>=J: continue
        n+=1
        print(b,v,kind,"1-|cos|=%.1e"%(1-sm),[f0.kind(s)[:8] or 'RATNL' for s in ss])
        # directions: along each edge there, and off
        D=[]
        for e in es[:3]:
            X=edge_pts(f0,e,400); X=X if np.linalg.norm(X[0]-P)<np.linalg.norm(X[-1]-P) else X[::-1]; d=X[1]-X[0]; D.append((f"e{e}",d/np.linalg.norm(d)))
        for t,d in D:
            for k_ in (.8,1.5,3,12,1e3,1e5):
                f=F(p); movev(f,v,P+k_*E*d); jobs.append((b,v,kind,t,k_,P,save(f,f"{out}/{b}-{v}-{t}-{k_}.step")))
for (b,v,kind,t,k_,P,p),r in zip(jobs,read([j[-1] for j in jobs])):
    q=r.split("\t")
    if q[0]=="OK":
        f=F(p+".back"); d=min(np.linalg.norm(f.vert(i)-P) for i in f.r if f.kind(i)=="VERTEX_POINT"); print(b,v,kind,t,k_,"OK","vertex built %.1e from the true one"%d)
    else: print(b,v,kind,t,k_,q[0]," ".join(q[3:])[13:120])
