from mut import *
import glob
# numbers cut to n significant digits, uncertainty = the last digit of the body's largest number
for p in sys.argv[1:]:
    f0=F(p); b=os.path.basename(p)[:-5]
    size=max(np.abs(f0.pt(i)).max() for i in f0.r if f0.kind(i)=="CARTESIAN_POINT")
    for n in (7,8,9):
        f=F(p); digits(f,n); u=10.0**(np.floor(np.log10(size))+1-n); unc(f,u)
        A=[e for e in wall_edges(f)]; w=0
        L=[e for e in A if args(f.r[e])[1]==args(f.r[e])[2]]
        adj=f.adj()
        for e in L:
            Q=edge_pts(f,e,40)
            w=max([w]+[np.abs(sdist(f.surf(s),Q)).max()/u for _,s in adj[e]])
        if not L: break
        q=f"nat/{b}-n{n}.step"; save(f,q); print(b,n,"u=%g"%u,"loops",len(L),"worst off a surface / u = %.3f"%w,flush=True)
