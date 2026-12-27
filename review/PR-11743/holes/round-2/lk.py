from mut import *
for p in sys.argv[1:]:
    f=F(p); A=f.adj()
    for e in wall_edges(f):
        a=args(f.r[e]); print(p,e,"loop" if a[1]==a[2] else "arc",f.r[ref(a[3])][:60],[(x,f.r[s][:50]) for x,s in A[e]], "len %.3g"%np.linalg.norm(np.diff(edge_pts(f,e,60),axis=0),axis=1).sum())
