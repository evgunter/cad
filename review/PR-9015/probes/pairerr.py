import sys,struct,collections
from fractions import Fraction as F
def fx(h): return F(struct.unpack('>d', bytes.fromhex(h))[0])
def vec(s): return [fx(x) for x in s.split(',')]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def sub(a,b): return [x-y for x,y in zip(a,b)]
for fn in sys.argv[1:]:
    worst=collections.defaultdict(float)
    for l in open(fn):
        r=l.rstrip('\n').split('\t')
        if r[0]!='pair' or not r[16].startswith('generic1:'): continue
        sine=float(r[3]); 
        if sine<1e-3: continue
        o1=vec(r[8]); u1=vec(r[9]); o2=vec(r[10]); u2=vec(r[11])
        a=dot(u1,u1); b=dot(u1,u2); c=dot(u2,u2); w=sub(o1,o2); d=dot(u1,w); e=dot(u2,w); den=a*c-b*b
        s=(b*e-c*d)/den
        x=[o+u*s for o,u in zip(o1,u1)]
        p=vec(','.join(r[16].split(':')[1].split(',')[:3]))
        err=float(dot(sub(p,x),sub(p,x)))**0.5
        key=(r[2],'sine=%g'%sine,'D=%s,%s'%(r[4],r[5]))
        worst[key]=max(worst[key],err)
    agg=collections.defaultdict(float)
    for k,v in worst.items(): agg[(k[1],k[2])]=max(agg[(k[1],k[2])],v)
    print(fn.split('/')[-1], {k:'%.1e'%v for k,v in sorted(agg.items())})
