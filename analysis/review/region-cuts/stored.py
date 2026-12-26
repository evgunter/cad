# stored.py <scene file> <name> <dir> : the prism's volume from its STORED planes and STORED vertices, against the meant one
import sys
from mpmath import mp,mpf,matrix,lu_solve,cos,sin,sqrt,pi
mp.dps=45
l=[x for x in open(sys.argv[1]) if x.split(';')[0]==sys.argv[2]][0]; f=[x.strip() for x in l.split(';')]
W=mpf(float(f[2])); P=[tuple(mpf(float(v)) for v in p.split(',')) for p in f[3].split()]
def rot(p):
    if f[5]=='0': return p
    q=[mpf(float(v)) for v in f[5].split(',')]; n=sqrt(sum(x*x for x in q[:3])); a=[x/n for x in q[:3]]; t=q[3]*pi/180; c,s=cos(t),sin(t); d=sum(a[i]*p[i] for i in range(3)); X=(a[1]*p[2]-a[2]*p[1],a[2]*p[0]-a[0]*p[2],a[0]*p[1]-a[1]*p[0])
    return tuple(p[i]*c+X[i]*s+a[i]*d*(1-c)+q[4+i] for i in range(3))
n=len(P); C={(i,s):rot((P[i][0],s*W/2,P[i][1])) for i in range(n) for s in(-1,1)}   # meant corners
sub=lambda a,b:tuple(x-y for x,y in zip(a,b)); dot=lambda a,b:sum(x*y for x,y in zip(a,b)); cr=lambda a,b:(a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
pl={}; vs={}
for x in open(f'{sys.argv[3]}/dump.{sys.argv[2]}'):
    w=x.split()
    if w[0]=='P': pl[w[1]]=([mpf(float(v)) for v in w[2:5]],[mpf(float(v)) for v in w[5:8]])
    if w[0]=='V':
        for k in w[4:]: vs.setdefault(k,[]).append([mpf(float(v)) for v in w[1:4]])
def match(o,nn):
    b=[k for k,(a,m) in pl.items() if abs(abs(dot(nn,m))-sqrt(dot(m,m)))<1e-9 and abs(dot(sub(a,o),nn))<1e-7]; return b
sides=[]
for i in range(n):
    a,b,c=C[i,-1],C[(i+1)%n,-1],C[i,1]; nn=cr(sub(b,a),sub(c,a)); L=sqrt(dot(nn,nn)); nn=tuple(x/L for x in nn); sides.append((a,nn,match(a,nn)))
caps={}
for s in(-1,1): a=C[0,s]; m=C[0,s]; nn=sub(C[0,1],C[0,-1]); L=sqrt(dot(nn,nn)); nn=tuple(x/L for x in nn); caps[s]=(a,nn,match(a,nn))
print('planes matched',[len(s[2]) for s in sides],[len(c[2]) for c in caps.values()])
def vol(K):
    o=K[0,-1]; t=mpf(0); tri=lambda a,b,c:dot(sub(a,o),cr(sub(b,o),sub(c,o)))/6
    for i in range(n):
        j=(i+1)%n; t+=tri(K[i,-1],K[j,-1],K[j,1])+tri(K[i,-1],K[j,1],K[i,1])
    for i in range(1,n-1): t+=tri(K[0,1],K[i,1],K[i+1,1])-tri(K[0,-1],K[i,-1],K[i+1,-1])
    return abs(t)
def meet(ps):
    A=matrix(3,3); b=matrix(3,1)
    for r,(o,m) in enumerate(ps):
        for c in range(3): A[r,c]=m[c]
        b[r]=dot(o,m)
    x=lu_solve(A,b); return tuple(x[i] for i in range(3))
pk=lambda e:pl[e[2][0]]
K={(i,s):meet([pk(sides[i-1]),pk(sides[i]),pk(caps[s])]) for i in range(n) for s in(-1,1)}
V0=vol(C); print('meant prism %.6f'%float(V0),' stored planes - meant %.3e'%float(vol(K)-V0))
# by the stored vertices: the mean offset of each face's vertices off the meant plane, times its area
d=mpf(0)
import itertools
for (a,nn,ks) in sides+list(caps.values()):
    k=ks[0]; off=[dot(sub(v,a),nn) for v in vs[k]]
    print('  face',k,'vertex offsets off the meant plane: %.1e .. %.1e'%(float(min(off)),float(max(off))))
