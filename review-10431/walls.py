# solids with a (p,q) wall, m spans in u, n spans in v. kinds: ell (rational), poly (parabola), cw (parabola, constant weight 2)
import sys,re
from fractions import Fraction as F
import os; src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'solid.py')).read(); exec(src)
def insert(kn,p,P,u): # Boehm, P list of tuples of Fractions
    k=max(i for i in range(len(kn)-1) if kn[i]<=u<kn[i+1]); Q=[]
    for i in range(len(P)+1):
        if i<=k-p: Q.append(P[i])
        elif i>k: Q.append(P[i-1])
        else:
            a=(u-kn[i])/(kn[i+p]-kn[i]); Q.append(tuple((1-a)*x+a*y for x,y in zip(P[i-1],P[i])))
    return kn[:k+1]+[u]+kn[k+1:],Q
def flat(kn):
    v=[];m=[]
    for k in kn:
        if v and v[-1]==k: m[-1]+=1
        else: v.append(k);m.append(1)
    return f"({', '.join(map(str,m))})",f"({', '.join(repr(float(x)) for x in v)})"
def solid(p,q,kind,m=1,n=1,H=2.0):
    base=gen(max(p,2),.5,kind=='ell') # template text
    if kind=='ell':
        w1=F(1,2); X,Y,W=[F(1),w1,F(0)],[F(0),w1,F(1)],[F(1),w1,F(1)]; g=[[F(1),F(5,4),F(7,8)][i%3] for i in range(p-1)]
        if p>2: X,Y,W=mul(X,g),mul(Y,g),mul(W,g)
    else:
        el=lambda r:mul(r,[F(1)]*(p-1)) if p>2 else r
        c=F(2) if kind=='cw' else F(1)
        X,Y,W=el([F(1),F(1),F(0)]),el([F(0),F(1),F(1)]),[F(1)]*(p+1)
        X,Y,W=[c*x for x in X],[c*x for x in Y],[c]*(p+1)
    kn=[F(0)]*(p+1)+[F(1)]*(p+1); P=list(zip(X,Y,W))
    for i in range(1,m): kn,P=insert(kn,p,P,F(i,m))
    kv=[F(0)]*(q+1)+[F(1)]*(q+1); Z=[(F(2*j,q),) for j in range(q+1)]
    for i in range(1,n): kv,Z=insert(kv,q,Z,F(i,n))
    zs=[float(z[0]) for z in Z]; pts=[(float(x/w),float(y/w)) for x,y,w in P]; ws=[float(w) for *_,w in P]
    # emit by calling gen's body with patched rows
    s=src[src.index('    L=[];'):]
    rational=kind!='poly'; mu,ku=flat(kn); mv,kvv=flat(kv)
    s=s.replace('kn=f"({p+1}, {p+1}), (0.0, 1.0), .UNSPECIFIED."','kn=f"{mu}, {ku}, .UNSPECIFIED."')
    s=s.replace('refs([P(x,y,0.0),P(x,y,H)]) for x,y in pts','refs([P(x,y,z) for z in zs]) for x,y in pts')
    s=s.replace('skn=f"({p+1}, {p+1}), (2, 2), (0.0, 1.0), (0.0, 1.0), .UNSPECIFIED."','skn=f"{mu}, {mv}, {ku}, {kvv}, .UNSPECIFIED."')
    s=s.replace('f"({w!r}, {w!r})" for w in ws','"("+", ".join([repr(w)]*len(zs))+")" for w in ws')
    s=s.replace("B_SPLINE_SURFACE({p}, 1,","B_SPLINE_SURFACE({p}, {q},").replace("KNOTS('', {p}, 1,","KNOTS('', {p}, {q},")
    code="def f(p,q,rational,pts,ws,zs,mu,ku,mv,kvv,H):\n"+s
    d=dict(globals()); exec(code,d); return d['f'](p,q,rational,pts,ws,zs,mu,ku,mv,kvv,H)
if __name__=='__main__':
    out=sys.argv[1]
    for a in sys.argv[2:]:
        kind,p,q,m,n=a.split(','); open(f"{out}/g_{kind}_{p}_{q}_{m}_{n}.step","w").write(solid(int(p),int(q),kind,int(m),int(n)))
