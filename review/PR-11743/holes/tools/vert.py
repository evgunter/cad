from mut import *
f=F(sys.argv[1]); v=int(sys.argv[2]); A=f.adj(); 
if f.kind(v)!="VERTEX_POINT": print(f.r[v][:200])
P=f.vert(v); print("vertex",P)
S=set()
for e in f.edges():
    a=args(f.r[e])
    if ref(a[1])==v or ref(a[2])==v:
        ci=f.curve3(ref(a[3])); print("edge",e,f.kind(ci),"start" if ref(a[1])==v else "end",[(x[1],f.kind(x[1])[:14]) for x in A[e]])
        S|={x[1] for x in A[e]}
        X=edge_pts(f,e,41); print("   length",np.linalg.norm(np.diff(X,axis=0),axis=1).sum())
        c=f.spline(ci)
        if c: print("   dist to curve",cfoot(c,P))
S=sorted(S); G=[]
for s in S:
    g=grad(f.surf(s),P[None])[0]; G.append(g); print("surf",s,f.kind(s)[:20],"off",sdist(f.surf(s),P[None])[0], g, f.surf(s)[3] if len(f.surf(s))==4 else "")
G=np.array(G); print("cos\n",np.round(G@G.T,6))
