from mut import *
for a in sys.argv[1:]:
    p,e=a.split(":"); e=int(e); f=F(p); A=args(f.r[e]); Q=edge_pts(f,e,4001); u=eps(f)
    print(p,e,"loop" if A[1]==A[2] else "arc","u=%g"%u,[("N" if "B_SPLINE_SURFACE" in f.r[s] else f.kind(s), "%.3f u"%(np.abs(sdist(f.surf(s),Q)).max()/u)) for _,s in f.adj()[e]],flush=True)
