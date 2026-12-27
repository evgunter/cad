"""accepted wander files: the short edge that came back against the file's own print between its vertices, and the lean of its plane from the print's own plane (whole ellipse's plane: 0.6)"""
from mut import *
R={}; cur=None
for l in open("arc.txt"):
    if l.startswith("=="): cur=l.split()[1]; continue
    a=l.split("\t"); R[(cur,a[1])]=(a[0],a[3][:75] if a[0]=="ERR" else "")
exec(open("wander.py").read().split("for p in sorted")[0].split("import glob")[1])
f_=lambda f,e:f.r[ref(args(f.r[e])[3])]
fs=sorted({k[1] for k in R if "/w-" in k[1] and k[1].endswith(".step")},key=lambda s:(float(s.rsplit("-",1)[1][:-5]),s))
for p in fs:
    h,m=R[("rv2-head",p)],R[("rv2-main",p)]; x=""
    print(p[4:-5].ljust(24),"head",h[0],"main",m[0],h[1] if h[0]=="ERR" else "",end=" ")
    if h[0]=="OK":
        subprocess.run([os.path.expanduser("~/bin/rv2-head"),"read",p],capture_output=True)
        B=F(p+".back"); N=F(p); seam=float(p.rsplit("-",1)[1][:-5]); u=1e-6
        un=max(np.abs(B.pt(i)).max() for i in B.r if B.kind(i)=="CARTESIAN_POINT"); sc=1000. if un<1 else 1.
        def arcs(f): 
            o=[]
            for e in f.edges():
                a=args(f.r[e])
                if a[1]!=a[2] and f.r[ref(a[3])].split("(")[0].strip() not in("LINE",): o.append(e)
            return o
        en=[e for e in arcs(N) if "B_SPLINE_CURVE_WITH" in f_(N,e)[:28]]
        en=en or arcs(N); en=en[-1] if len(en)==1 else min(en,key=lambda e:abs(e-0) )
        c,s,t,_=span(N,en); Y=cev(c,np.linspace(min(s,t),max(s,t),41))[0]
        for e in arcs(B):
            K=f_(B,e)
            if not K.startswith("ELLIPSE"): print(K[:20],end=" "); continue
            a=args(K); ax=args(B.r[ref(a[1])]); o=B.pt(ref(ax[1]))*sc; n=B.pt(ref(ax[2])); n/=np.linalg.norm(n); w=np.array([-np.sin(.6),0,np.cos(.6)])
            # the ellipse is the cylinder's section: compare heights on the wall, squeezed by the edge's own slope
            z=o[2]-(n[0]*(Y[:,0]-o[0])+n[1]*(Y[:,1]-o[1]))/n[2]; d=np.abs(z-Y[:,2]).max()/u
            print("[lean %.3g, print off it %.3g u]"%(np.arccos(min(1,abs(n@w))),d),end=" ")
    print(flush=True)
