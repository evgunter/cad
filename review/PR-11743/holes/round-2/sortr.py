"""each refusal naming an edge by EdgeOnDescription or 'not read as the edge': print's own distance from its surfaces, and the flatness of a spline wall. usage: sortr.py tsv..."""
from mut import *
from concurrent.futures import ProcessPoolExecutor as PP
def one(a):
    p,e,why=a; f=F(p); u=eps(f); E=args(f.r[e]); Q=edge_pts(f,e,2001); o=[]; flat=False
    for _,s in f.adj()[e]:
        S=f.surf(s); o.append(np.abs(sdist(S,Q)).max()/u)
        if S[0]=="N":
            X=S[5].reshape(-1,3); X=X-X.mean(0); fl=np.linalg.svd(X)[2][2]; w=np.abs(X@fl).max()/u; flat|=w<=1; o[-1]=(round(o[-1],3),"net off a plane %.2g u"%w)
        else: o[-1]=(round(o[-1],3),S[0])
    k=[x[0] for x in o]; c="HONEST MISS" if max(k)>1 else "FLAT WALL" if flat else "SOUND"
    return f"{c}\t{'/'.join(p.split('/')[-2:])}\t#{e}\t{'loop' if E[1]==E[2] else 'arc'}\tu={u:g}\t{o}\t{why}"
J=[]
for t in sys.argv[1:]:
    for l in open(t):
        a=l.rstrip("\n").split("\t")
        m=re.search(r"#(\d+): the file's statements miss each other by at least ([\d.e-]+) m \(step_import::Reading::EdgeOnDescription|edge #(\d+): (an edge whose printed)",a[3]) if a[0]=="ERR" else None
        if m: J.append((a[1],int(m[1] or m[3]),m[2] or m[4]))
with PP(2) as x:
    for r in x.map(one,J): print(r,flush=True)
