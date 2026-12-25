import sys, math, random, re, numpy as np
sys.path.insert(0, __import__('os').path.join(__import__('os').path.dirname(__file__), '..'))
import r2_10814_survey as R
stage=sys.argv[1]
rng=random.Random(77)
pairs=[]
while len(pairs)<120:
    ka,kb=rng.choice("LCE"),rng.choice("LCE")
    if ka==kb=="L": continue
    p,tp,rp=R.carrier(rng,ka,rng.random()<0.5,0.0)
    gap=rng.choice([0,0.5,-0.5,0.85])*1e-9
    q,tq,rq=R.carrier(rng,kb,rng.random()<0.5,gap)
    reach=R.band_reach(p,q,tq,rq,0.9e-9)
    if reach is None or not(1e-6<max(reach)<3e-3): continue
    pairs.append((p,tp,q,tq))
def spec(c,at):
    return f"{c.spec()} {at-1.0!r} {at+1.0!r} {at!r}"
if stage=='1':
    out=[f"K p{i} | {spec(p,tp)} | {spec(q,tq)}" for i,(p,tp,q,tq) in enumerate(pairs)]
    open('ival1.txt','w').write("\n".join(out)+"\n")
else:
    w=float(sys.argv[2])
    ends={}
    for l in open('oival1.txt'):
        m=re.search(r'about=Touch:\w+:\w+:\w+:\[\(([^,]+),([^)]+)\),\(([^,]+),([^)]+)\)\]',l)
        if m: ends[l.split()[1]]=[float(x) for x in m.groups()]
    out=[]
    for i,(p,tp,q,tq) in enumerate(pairs):
        if f"p{i}" not in ends: continue
        a0,b0,a1,b1=ends[f"p{i}"]
        for which,(ea,eb) in enumerate(((a0,b0),(a1,b1))):
            for da in (-3,-1,-0.4,0,0.4,1,3):
                # a point of the second curve near its end of the arc, and its foot on the first
                tb=eb+da*w
                pt=q.pt(tb); ta=R.foot(p,pt,ea)
                for k,(sa,sb) in enumerate(((0,0),(0.9,0.9),(-0.9,-0.9),(0.9,-0.9),(-0.9,0.9))):
                    out.append(f"K p{i}e{which}d{da}m{k} | {spec(p,ta+sa*w)} | {spec(q,tb+sb*w)}")
    open('ival2.txt','w').write("\n".join(out)+"\n")
