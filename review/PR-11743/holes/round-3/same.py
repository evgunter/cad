"""vertices and edges of what came back, two runs: usage same.py DIR_A DIR_B (or mb against its base)"""
from mut import *
from concurrent.futures import ProcessPoolExecutor as PP
import glob
def body(p):
    f=F(p); V=np.array([f.vert(i) for i in f.r if f.kind(i)=="VERTEX_POINT"])
    E=[]
    for e in f.edges():
        c,s,t,_=span(f,e) if f.kind(ref(args(f.r[e])[3])) not in() else None; E.append(cev(c,np.array([(s+t)/2]))[0])
    return V
def d(a,b):
    D=np.linalg.norm(a[:,None]-b[None],axis=2); return max(D.min(0).max(),D.min(1).max()) if len(a)==len(b) else np.inf
def one(q):
    a,b=q
    if open(a,'rb').read()==open(b,'rb').read(): return q,"bytes",0.
    f,g=F(a),F(b); va,vb=[np.array([h.vert(i) for i in h.r if h.kind(i)=="VERTEX_POINT"]) for h in (f,g)]
    pa,pb=[np.array([h.pt(i) for i in h.r if h.kind(i)=="CARTESIAN_POINT"]) for h in (f,g)]
    return q,"differs",d(va,vb),(np.abs(pa-pb).max() if pa.shape==pb.shape else -1)
if __name__=="__main__":
    Q=[]
    if sys.argv[1]=="mb":
        for l in open("mb.rv3-head.tsv"):
            a=l.split("\t")
            if a[0]=="OK": Q.append((a[1]+".back","x/rv2-head-g9/%s.step.back"%a[1][3:].split("-")[0]))
    else:
        for l in open(sys.argv[3]):
            a=l.split("\t"); n=os.path.basename(a[1])+".back"
            if a[0]=="OK" and os.path.exists(f"{sys.argv[1]}/{n}"): Q.append((f"{sys.argv[1]}/{n}",f"{sys.argv[2]}/{n}"))
    with PP(2) as x: R=list(x.map(one,Q))
    print(len(R),"pairs,",sum(r[1]=="bytes" for r in R),"byte for byte; worst vertex",max([r[2] for r in R]+[0]))
    for r in sorted([r for r in R if r[1]!="bytes"],key=lambda r:-r[2])[:8]: print("  ",r)
