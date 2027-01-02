"""a polynomial wall of degree 1 in u: knots put in at u0 and u1 (exact; each is a crease), and v raised. usage: crease.py in out face u0 u1 pv"""
from mut import *
src,out,face,u0,u1,pv=sys.argv[1:7]; face=int(face); u0,u1,pv=float(u0),float(u1),int(pv); f=F(src); s=ref(args(f.r[face])[2]); _,p,q,U,V,P,W=f.surf(s); assert p==1 and np.ptp(W)==0,(p,q)
N=[max(f.r)+1]
def add(t): f.r[N[0]]=t; N[0]+=1; return N[0]-1
def kn(X): k,c=np.unique(X,return_counts=True); return "("+",".join(map(str,c))+")","("+",".join(num(x) for x in k)+")"
U2=np.sort(np.concatenate([U,[u0,u1]])); P=np.einsum('ij,jkd->ikd',basis(1,U,np.clip(U2[1:-1],U[1],U[-2]))[0],P)
if pv>q:
    k,c=np.unique(V,return_counts=True); V2=np.repeat(k,c+(pv-q)); n=len(V2)-pv-1; x=np.array([np.mean(V2[i+1:i+pv+1]) for i in range(n)])
    P=np.einsum('ij,kjd->kid',np.linalg.solve(basis(pv,V2,x)[0],basis(q,V,x)[0]),P); V,q=V2,pv
rows="("+",".join("("+",".join("#%d"%add("CARTESIAN_POINT('',("+",".join(num(c) for c in x)+"))") for x in r)+")" for r in P)+")"; a,b=kn(U2),kn(V)
f.r[s]=f"B_SPLINE_SURFACE_WITH_KNOTS('',1,{q},{rows},.UNSPECIFIED.,.F.,.F.,.F.,{a[0]},{b[0]},{a[1]},{b[1]},.UNSPECIFIED.)"; save(f,out)
