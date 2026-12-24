import sys,struct
from fractions import Fraction as F
from math import comb,sqrt
f=lambda s:struct.unpack('>d',bytes.fromhex(s))[0]
fl=lambda s:[f(x) for x in s.split(',')]
iv=lambda s:[tuple(f(y) for y in x.split(':')) for x in s.split(',')]
def bern(c,t): # exact de casteljau with derivs 0..2 of a Bezier row
    p=len(c)-1
    ev=lambda r:sum(comb(len(r)-1,i)*t**i*(1-t)**(len(r)-1-i)*x for i,x in enumerate(r))
    d1=[p*(c[i+1]-c[i]) for i in range(p)]; d2=[(p-1)*(d1[i+1]-d1[i]) for i in range(p-1)] or [F(0)]
    return ev(c),ev(d1),ev(d2)
def quot(a,w): # value and derivs of a/w
    s=a[0]/w[0]; s1=(a[1]-s*w[1])/w[0]; s2=(a[2]-2*s1*w[1]-s*w[2])/w[0]; return s,s1,s2
n2=lambda v:sqrt(float(sum(x*x for x in v)))
bad=0; eps=1e-12
for l in open(sys.argv[1]):
    t=l.split()
    if t[0]=='C':
        X=[list(map(F,fl(s))) for s in t[3:6]]; w=list(map(F,fl(t[6]))); lo,hi,ac=map(f,t[7:10])
        H=[[a*b for a,b in zip(x,w)] for x in X]; S=[];A=[]
        for k in range(0,41):
            u=F(k,40); W=bern(w,u); q=[quot(bern(r,u),W) for r in H]; S.append(n2([x[1] for x in q])); A.append(n2([x[2] for x in q]))
        viol=(lo>min(S)*(1+eps))+(hi<max(S)*(1-eps))+(ac<max(A)*(1-eps)); bad+=viol
        print(f"curve {t[1]:6} p{t[2]:3} speed [{lo:.4g},{hi:.4g}] true [{min(S):.4g},{max(S):.4g}] accel {ac:.4g} true {max(A):.4g} viol {viol} t {t[10]}")
    else:
        p=int(t[2]); X=[list(map(F,fl(s))) for s in t[3:6]]; w=list(map(F,fl(t[6]))); viol=0; su,sv,af=map(f,t[7:10]); r=[]
        def at(u,v):
            def ch(c):
                a,b=c[0::2],c[1::2]; A,B=bern(a,u),bern(b,u); M=[x*(1-v)+y*v for x,y in zip(A,B)]; D=[y-x for x,y in zip(A,B)]
                return M[0],M[1],D[0],M[2],D[1] # f,fu,fv,fuu,fuv
            W=ch(w); o=[]
            for x in X:
                a=ch([p*q for p,q in zip(x,w)]); s=a[0]/W[0]; du=(a[1]-s*W[1])/W[0]; dv=(a[2]-s*W[2])/W[0]
                uu=(a[3]-2*du*W[1]-s*W[3])/W[0]; uv=(a[4]-du*W[2]-dv*W[1]-s*W[4])/W[0]; vv=-2*dv*W[2]/W[0]
                o.append((du,dv,uu,uv,vv))
            return list(zip(*o))
        cells=t[10].split('|'); wid=0
        for c in cells:
            q=c.split('/'); u0,u1,v0,v1=map(F,fl(q[0])); ms,mi,sus=fl(q[1]); boxes=[iv(x) for x in q[2:6]]
            for a in (0,F(1,3),1):
                for b in (0,F(1,2),1):
                    d=at(u0+(u1-u0)*a,v0+(v1-v0)*b); du,dv=d[0],d[1]
                    m=n2([du[1]*dv[2]-du[2]*dv[1],du[2]*dv[0]-du[0]*dv[2],du[0]*dv[1]-du[1]*dv[0]])
                    viol+=(ms<m*(1-eps))+(mi>m*(1+eps))+(sus<n2(du)*(1-eps))+(af>m*(1+eps))+(su<n2(du)*(1-eps))+(sv<n2(dv)*(1-eps))
                    for bx,val in zip(boxes,(d[0],d[2],d[3],d[4])):
                        for (L,U),x in zip(bx,val): viol+= not(F(L)<=x<=F(U))
            r.append((mi,ms))
        bad+=viol; print(f"surf {t[1]} p{p} ncells {len(cells)} area floor {af:.4g} m0 [{r[0][0]:.4g},{r[0][1]:.4g}] viol {viol} t {t[11]}",flush=True)
print('BAD',bad)
