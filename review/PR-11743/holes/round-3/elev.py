"""raises the degree of spline walls, exactly: every wall with more than one bound ('ring'), with one ('one') or all. usage: elev.py in out ring|one|all pu pv"""
from mut import *
src,out,who,pu,pv=sys.argv[1:6]; pu,pv=int(pu),int(pv); f=F(src); N=[max(f.r)+1]
def add(t): f.r[N[0]]=t; N[0]+=1; return N[0]-1
def up(p,U,q):
    k,c=np.unique(U,return_counts=True); V=np.repeat(k,c+(q-p)); n=len(V)-q-1
    x=np.array([np.mean(V[i+1:i+q+1]) for i in range(n)]); x=np.clip(x,k[0],k[-1]); return V,np.linalg.solve(basis(q,V,x)[0],basis(p,U,x)[0])
def kn(X): k,c=np.unique(X,return_counts=True); return "("+",".join(map(str,c))+")","("+",".join(num(x) for x in k)+")"
done={}
for i in list(f.r):
    if f.kind(i)!="ADVANCED_FACE": continue
    a=args(f.r[i]); nb=len(re.findall(r"#\d+",a[1])); s=ref(a[2]); S=f.surf(s)
    if S[0]!="N" or s in done or (who=="ring" and nb<2) or (who=="one" and nb>1): continue
    _,p,q,U,V,P,W=S; rat=np.ptp(W)>0; P0=P
    X=np.concatenate([P*W[...,None],W[...,None]],2)
    U2,A=up(p,U,max(p,pu)); V2,B=up(q,V,max(q,pv)); Y=np.einsum('ij,kl,jld->ikd',A,B,X); w=Y[...,3]; P=Y[...,:3]/w[...,None]
    rows="("+",".join("("+",".join("#%d"%add("CARTESIAN_POINT('',("+",".join(num(c) for c in x)+"))") for x in r)+")" for r in P)+")"
    ku,kv=kn(U2),kn(V2); d=(max(p,pu),max(q,pv))
    if rat:
        ws="("+",".join("("+",".join(num(c) for c in r)+")" for r in w)+")"
        f.r[s]=f"(BOUNDED_SURFACE() B_SPLINE_SURFACE({d[0]},{d[1]},{rows},.UNSPECIFIED.,.F.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS({ku[0]},{kv[0]},{ku[1]},{kv[1]},.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE({ws}) REPRESENTATION_ITEM('') SURFACE())"
    else: f.r[s]=f"B_SPLINE_SURFACE_WITH_KNOTS('',{d[0]},{d[1]},{rows},.UNSPECIFIED.,.F.,.F.,.F.,{ku[0]},{kv[0]},{ku[1]},{kv[1]},.UNSPECIFIED.)"
    done[s]=(nb,(p,q),d,"rational" if rat else "poly")
save(f,out); print(out,done,flush=True)
