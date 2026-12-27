import sys, struct
from mpmath import mp, mpf, sqrt
mp.dps=60
f=lambda h: mpf(struct.unpack('>d',bytes.fromhex(h))[0])
from collections import defaultdict
W=defaultdict(lambda:[mpf(0),mpf(0)])
nn=0
for l in open(sys.argv[1]):
    if not l.startswith('F'): continue
    p=l.split()
    key=(p[1],p[3]); v=p[4:]
    if 'none' in v: nn+=1; print(l); continue
    x=[f(h) for h in v]
    o,a,q,r,new,old=x[0:3],x[3:6],x[6:9],x[9],x[10:13],x[13:16]
    n2=sum(c*c for c in a); w=[q[i]-o[i] for i in range(3)]
    t=sum(w[i]*a[i] for i in range(3))/n2
    off=[w[i]-t*a[i] for i in range(3)]; rho=sqrt(sum(c*c for c in off))
    foot=[o[i]+t*a[i]+off[i]*r/rho for i in range(3)]
    size=max(abs(c) for c in o+q+foot); 
    for j,y in enumerate((new,old)):
        e=sqrt(sum((y[i]-foot[i])**2 for i in range(3)))/(max(size,mpf(1)*r))
        W[key][j]=max(W[key][j],e)
u=mpf(2)**-53
print("origin k : worst new, worst old  (units of u * largest coordinate), ratio")
for k in sorted(W,key=lambda k:(float(k[0]),float(k[1]))): 
    a,b=W[k]; print(k, mp.nstr(a/u,5), mp.nstr(b/u,5), mp.nstr(a/b,4))
