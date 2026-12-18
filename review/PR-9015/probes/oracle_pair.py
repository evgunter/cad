import sys, struct, collections
from fractions import Fraction as F
from mpmath import mp, mpf, sqrt
mp.dps=60
def fx(h): return F(struct.unpack('>d', bytes.fromhex(h))[0])
def vec(s): return [fx(x) for x in s.split(',')]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def sub(a,b): return [x-y for x,y in zip(a,b)]
def M(fr): return mpf(fr.numerator)/mpf(fr.denominator)
K=10.0
def segdist(o1,u1,sa,o2,u2,sb):
    # exact-ish minimum distance between two segments (mp): clamp the closest-approach params
    a=dot(u1,u1); b=dot(u1,u2); c=dot(u2,u2); w=sub(o1,o2); d=dot(u1,w); e=dot(u2,w)
    den=a*c-b*b
    cands=[]
    if den!=0:
        s=(b*e-c*d)/den; t=(a*e-b*d)/den
        if sa[0]<=s<=sa[1] and sb[0]<=t<=sb[1]: cands.append((s,t))
    for s in sa:
        t=(e+b*s)/c; t=min(max(t,sb[0]),sb[1]); cands.append((s,t))
    for t in sb:
        s=(-d+b*t)/a; s=min(max(s,sa[0]),sa[1]); cands.append((s,t))
    best=None
    for s,t in cands:
        p=[o+u*s for o,u in zip(o1,u1)]; q=[o+u*t for o,u in zip(o2,u2)]; dd=dot(sub(p,q),sub(p,q))
        if best is None or dd<best: best=dd
    return sqrt(M(best))
def load(fn):
    d={}
    for l in open(fn):
        r=l.rstrip('\n').split('\t')
        if r[0]=='pair': d[tuple(r[1:16])]=r[16]
    return d
files=sys.argv[1:]; data=[load(f) for f in files]
tall=[collections.Counter() for _ in files]; mv=collections.Counter(); shown=0
for key in data[0]:
    eps=float(key[0]); o1=vec(key[7]); u1=vec(key[8]); o2=vec(key[9]); u2=vec(key[10]); sa=(fx(key[11]),fx(key[12])); sb=(fx(key[13]),fx(key[14]))
    dist=segdist(o1,u1,sa,o2,u2,sb)
    out=dist>K*eps
    cls=[]
    for i,d in enumerate(data):
        v=d[key]; c=v.split(':')[0].rstrip('0123456789'); cls.append(c)
        tall[i][(c,'out' if out else ('in' if dist>eps else 'zero'))]+=1
        if c in('apart','parallel') and dist<=eps:
            tall[i]['WRONG apart']+=1
            if shown<20: shown+=1; print('WRONG',files[i].split('/')[-1],key[:7],float(dist),v[:40])
        if c=='refused' and out: tall[i]['refused_out']+=1
    if len(cls)>1 and cls[0]!=cls[1]: mv[(key[2] if False else key[1],'out' if out else 'in',cls[0],cls[1])]+=1
for f,t in zip(files,tall): print(f.split('/')[-1],dict(sorted(t.items(),key=str)))
for k in sorted(mv): print('MOVED',k,mv[k])
