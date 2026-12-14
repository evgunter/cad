# exact truth for a mesh of two outward tetrahedra: fail iff closed tets meet in a set of dimension >= 2
from fractions import Fraction as F
import itertools, ast, sys
def sub(a,b): return tuple(x-y for x,y in zip(a,b))
def cross(a,b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def in_tet(P,x):
    c=tuple(sum(p[i] for p in P)/4 for i in range(3))
    for f in itertools.combinations(range(4),3):
        a,b,cc=[P[i] for i in f]; n=cross(sub(b,a),sub(cc,a))
        if dot(n,sub(x,a))*dot(n,sub(c,a))<0: return False
    return True
def seg_seg(p,q,r,s):
    # points of [p,q] ∩ [r,s] (endpoints of the overlap if collinear)
    d1=sub(q,p); d2=sub(s,r); n=cross(d1,d2); w=sub(r,p)
    if n==(0,0,0):
        if cross(d1,w)!=(0,0,0): return []
        L=dot(d1,d1); t0=dot(sub(r,p),d1)/L; t1=dot(sub(s,p),d1)/L
        lo=max(F(0),min(t0,t1)); hi=min(F(1),max(t0,t1))
        return [] if lo>hi else [tuple(pi+t*di for pi,di in zip(p,d1)) for t in (lo,hi)]
    if dot(w,n)!=0: return []
    nn=dot(n,n); t=dot(cross(w,d2),n)/nn; u=dot(cross(w,d1),n)/nn
    return [tuple(pi+t*di for pi,di in zip(p,d1))] if 0<=t<=1 and 0<=u<=1 else []
def seg_tri(p,q,tri):
    a,b,c=tri; n=cross(sub(b,a),sub(c,a)); dp=dot(n,sub(p,a)); dq=dot(n,sub(q,a))
    if dp==0 and dq==0:
        out=[]
        for u,v in ((a,b),(b,c),(c,a)): out+=seg_seg(p,q,u,v)
        return out
    if dp*dq>0: return []
    s=dp/(dp-dq); x=tuple(pi+s*(qi-pi) for pi,qi in zip(p,q))
    sg=[dot(n,cross(sub(v,u),sub(x,u))) for u,v in ((a,b),(b,c),(c,a))]
    return [x] if all(v>=0 for v in sg) else []
def rank(pts):
    pts=list(set(pts))
    if not pts: return -1
    o=pts[0]; vs=[sub(p,o) for p in pts[1:] if p!=o]
    if not vs: return 0
    v1=vs[0]
    v2=next((v for v in vs if cross(v1,v)!=(0,0,0)),None)
    if v2 is None: return 1
    n=cross(v1,v2)
    return 3 if any(dot(n,v)!=0 for v in vs) else 2
if __name__ == '__main__':
    for name in sys.argv[1:]:
        for li,line in enumerate(open(name)):
            tris=ast.literal_eval(line)
            if len(tris)!=8: print(name,li,"not two tets:",len(tris)); continue
            T=[[tuple(F(c) for c in p) for p in t] for t in tris]
            A=sorted(set(p for t in T[:4] for p in t)); B=sorted(set(p for t in T[4:] for p in t))
            pts=[p for p in A if in_tet(B,p)]+[p for p in B if in_tet(A,p)]
            for X,Y in ((A,B),(B,A)):
                for p,q in itertools.combinations(X,2):
                    for f in itertools.combinations(Y,3): pts+=seg_tri(p,q,f)
            r=rank(pts)
            ext=max((max(abs(float(a-b)) for a,b in zip(p,pts[0])) for p in pts), default=0)
            print(name.split('/')[-1],li,"dim of A∩B =",r,"=> truth:", "FAIL" if r>=2 else "PASS", "extent %.2e"%ext)
