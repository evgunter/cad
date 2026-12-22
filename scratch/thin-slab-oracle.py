"""Exact distance of each probed part to the convex planar face it is asked against.
Reads PART/SLAB/VERDICT/DOOR lines. Rational arithmetic on the f64 vertices; sqrt at 60 digits.
Independent of the kernel: face = convex hull of its vertices, as two triangles."""
import sys,re,ast
from fractions import Fraction as F
from decimal import Decimal,getcontext
getcontext().prec=60
def D(q): return Decimal(q.numerator)/Decimal(q.denominator)
sub=lambda a,b:[x-y for x,y in zip(a,b)]
dot=lambda a,b:sum(x*y for x,y in zip(a,b))
add=lambda a,b,t:[x+t*y for x,y in zip(a,b)]
cross=lambda a,b:[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
cl=lambda t:min(max(t,F(0)),F(1))
def ptseg2(p,a,b):
    d=sub(b,a); t=cl(dot(sub(p,a),d)/dot(d,d)); r=sub(p,add(a,d,t)); return dot(r,r)
def segseg2(p,q,a,b):
    c=min(ptseg2(p,a,b),ptseg2(q,a,b),ptseg2(a,p,q),ptseg2(b,p,q))
    u,v,w=sub(q,p),sub(b,a),sub(p,a)
    A,B,C,d,e=dot(u,u),dot(u,v),dot(v,v),dot(u,w),dot(v,w); det=A*C-B*B
    if det!=0:
        s,t=(B*e-C*d)/det,(A*e-B*d)/det
        if 0<=s<=1 and 0<=t<=1:
            r=sub(add(p,u,s),add(a,v,t)); c=min(c,dot(r,r))
    return c
def pttri2(p,T):
    a,b,c=T; n=cross(sub(b,a),sub(c,a)); nn=dot(n,n)
    h=dot(sub(p,a),n)
    s=[dot(cross(sub(y,x),sub(p,x)),n) for x,y in((a,b),(b,c),(c,a))]
    if all(k>=0 for k in s): return h*h/nn
    return min(ptseg2(p,a,b),ptseg2(p,b,c),ptseg2(p,c,a))
def segtri2(p,q,T):
    m=min(pttri2(p,T),pttri2(q,T),*(segseg2(p,q,T[i],T[(i+1)%3]) for i in range(3)))
    a,b,c=T; n=cross(sub(b,a),sub(c,a)); hp,hq=dot(sub(p,a),n),dot(sub(q,a),n)
    if hp*hq<0:
        x=add(p,sub(q,p),hp/(hp-hq)); m=min(m,pttri2(x,T)) 
    return m
def mid(r): return [ (F(lo)+F(hi))/2 for lo,hi in r]
def quad(vs):
    # order a planar convex quad: pick the split whose diagonals cross
    a,b,c,d=vs
    for o in((a,b,c,d),(a,c,b,d),(a,b,d,c)):
        n=[cross(sub(o[(i+1)%4],o[i]),sub(o[(i+2)%4],o[(i+1)%4])) for i in range(4)]
        if all(dot(n[0],k)>0 for k in n): return o
    raise SystemExit("no convex order")
for l in open(sys.argv[1]):
    if l.startswith(("SLAB","VERDICT","DOOR","MIRRORED")): print(l.strip()[:900]); continue
    if not l.startswith("PART"): continue
    g=lambda k,e:re.search(k+"=(.*?)"+e,l).group(1)
    read=g("read"," band="); 
    if '--all' not in sys.argv and read=="Clear": continue
    esc=F(float(re.search(r"band=\(.*?,(.*?)\)",l).group(1)))
    ends=[mid(r) for r in ast.literal_eval(g("ends"," plane"))]
    raw=re.search(r"verts=(.*)$",l).group(1)
    vs=[mid(r) for r in ast.literal_eval(re.sub(r"VertexKey\((\w+)\)",r"'\1'",raw)) for r in [r[1]]]
    o=quad(vs)
    p,q=ends[0],ends[-1]
    f2=[pttri2(p,t) if len(ends)==1 else segtri2(p,q,t) for t in(o[:3],(o[0],o[2],o[3]))]
    d=D(min(f2)).sqrt(); wid=max(D(F(h)-F(lo)) for r in ast.literal_eval(g("ends"," plane")) for lo,h in r)
    print("  ",g("pair"," mine"),"mine",g("mine"," face"),"part",g("part"," read"),"read",read,"\n      exact d/Ke-1 = %.4e  (d=%.17e, Ke=%.17e) end width %.1e"%(d/D(esc)-1,d,D(esc),wid))
