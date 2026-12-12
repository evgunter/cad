import sys, struct
from collections import Counter
from mpmath import mp, mpf, sqrt, fabs
mp.dps=60
f=lambda h: mpf(struct.unpack(">d", bytes.fromhex(h))[0]); vec=lambda s:[f(x) for x in s.split()]
dot=lambda a,b: sum(x*y for x,y in zip(a,b))
cross=lambda a,b:[a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
b=[l.rstrip("\n").split("\t") for l in open(sys.argv[1])]; h=[l.rstrip("\n").split("\t") for l in open(sys.argv[2])]
out=Counter()
for x,y in zip(b,h):
    if x[13]==y[13]: continue
    eps,keps=mpf(x[1]),mpf(x[2])
    o1,a1,r1,o2,a2,r2=vec(x[3]),vec(x[4]),f(x[5]),vec(x[6]),vec(x[7]),f(x[8])
    n=cross(a1,a2); e=fabs(dot([p-q for p,q in zip(o2,o1)],n))/sqrt(dot(n,n))
    outer=e-(r1+r2); nest=e-fabs(r1-r2)
    def band(m): return "zero" if fabs(m)<=eps else ("neg" if m<=-keps else "pos" if m>=keps else "gap")
    out[(x[10], y[13], "outer:"+band(outer), "nest:"+band(nest))]+=1
    if '-v' in sys.argv: print(x[10], x[12], y[13], "outer", mp.nstr(outer,4), "nest", mp.nstr(nest,4), "base:", x[13])
for k,v in out.most_common(): print(v,k)
