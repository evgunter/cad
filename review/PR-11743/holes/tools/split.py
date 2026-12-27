from mut import *
out=os.path.expanduser("~/w/split"); os.makedirs(out,exist_ok=True)
def split(f,e,w):
    n=max(f.r)+1
    f.r[n]="CARTESIAN_POINT('',("+",".join(num(x) for x in w)+"))"; f.r[n+1]=f"VERTEX_POINT('',#{n})"; W=n+1
    a=args(f.r[e]); e2=n+2; f.r[e]=f"EDGE_CURVE('',{a[1]},#{W},{a[3]},.T.)"; f.r[e2]=f"EDGE_CURVE('',#{W},{a[2]},{a[3]},.T.)"; n+=3
    for i in list(f.r):
        if f.kind(i)=="ORIENTED_EDGE" and ref(args(f.r[i])[3])==e:
            s=args(f.r[i])[4]; f.r[n]=f"ORIENTED_EDGE('',*,*,#{e2},{s})"
            for l in f.r:
                if f.kind(l)=="EDGE_LOOP" and re.search(rf"#{i}\b",f.r[l]):
                    f.r[l]=re.sub(rf"#{i}\b",f"#{i},#{n}" if s==".T." else f"#{n},#{i}",f.r[l])
            n+=1
    return e2
jobs=[]
if __name__!="__main__": sys.argv=sys.argv[:1]
for p in sys.argv[1:]:
    b=os.path.basename(p)[:-5]; f0=F(p)
    e=[e for e in wall_edges(f0) if span(f0,e)[3]][0]; c,lo,hi,_=span(f0,e); assert args(f0.r[e])[4]==".T."
    at=lambda s:cev(c,lo+np.mod(np.asarray(s,float),1)*(hi-lo) if np.ndim(s) else lo+(s%1)*(hi-lo))[0]
    def go(tag,q,P1,P2,unc_=None):
        f=F(p); e2=split(f,e,at(q)[0])
        if P1 is not None: putcurve(f,e,fitc(at(P1)))
        if P2 is not None: putcurve(f,e2,fitc(at(P2)))
        if unc_: unc(f,unc_)
        jobs.append((b,tag,save(f,f"{out}/{b}-{tag}.step")))
    N=500
    for q in (.04,.5,.9):
        A=np.linspace(0,q,N); B=np.linspace(q,1,N)
        go(f"honest{q}",q,A,B); go(f"whole{q}",q,None,None)
        m=q/2; W=np.linspace(m,m+1,N+200); go(f"thru{q}",q,W,B)   # closed print that starts inside the first edge
        m=q/4; W=np.linspace(m,m+1,N+200); go(f"thruq{q}",q,W,B)
        go(f"swap1-{q}",q,np.linspace(1,q,N),B); go(f"swap2-{q}",q,np.linspace(1,q,N),np.linspace(q,0,N)); go(f"rev{q}",q,A[::-1],B)
        U=1e-5
        x=np.linspace(0,1,N); go(f"C-honest{q}",q,A,B,U); go(f"C-swap1-{q}",q,np.linspace(1,q,N),B,U); go(f"C-swap2-{q}",q,np.linspace(1,q,N),np.linspace(q,0,N),U)
        go(f"C-fold{q}",q,q*(x-.08*np.sin(6*np.pi*x)),B,U); go(f"C-foldmid{q}",q,q*(x+.12*np.sin(4*np.pi*x)),B,U)
        go(f"C-thrice{q}",q,q*(.5-.5*np.cos(3*np.pi*x)),B,U); go(f"C-round2-{q}",q,np.linspace(0,1+q,N),B,U)
for (b,tag,p),r in zip(jobs,read([j[2] for j in jobs])):
    q=r.split("\t")
    if q[0]=="OK":
        z=judge(p+".back",p); j=f"pol={z['pol']:.1e} vert={z['vert']:.1e} offsurf={z['offsurf']:.1e} n={z['edges']} vol {q[3][:12]}"
    else: j=" ".join(q[3:])[13:230]
    print(b,tag,q[0],j,flush=True)
