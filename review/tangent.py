"""python3 tangent.py SEED COUNT: a round hole in a round face ('in'), or two round holes ('out'), whose centres stand on one
meridian, so that they are nearest on it and the metres between them there are the meridian's own: sound faces, a drawn number
of ε apart. The id: family, i, 'short', kappa, a, gap/ε, r, q."""
import sys
from lib import *
rng=random.Random(int(sys.argv[1])); i=0
while i<int(sys.argv[2]):
    kap=rng.choice([0.01,0.1,1.0,1.5,10.0,100.0]); a=rng.choice([0.05,1.0,1.0,20.0,1000.0]); pl=Place(a,kap)
    fam=rng.choice(['in','out']); r=mpf(10**rng.uniform(-1.5,0.1)); q=mpf(rng.choice([0.05,0.3,0.6,0.9,0.99]) if fam=='in' else rng.uniform(0.05,1)); r2=r*q
    th=mpf(rng.uniform(0,math.pi)); az=mpf(rng.uniform(-3,3)); sg=rng.choice([1,-1]); at=lambda t:(mp.sin(t)*mp.cos(az),mp.sin(t)*mp.sin(az),mp.cos(t))
    n=rng.choice([12,20,50,200]); touch=th+sg*r; speed=mpf(a)*mp.sqrt(mp.cos(touch)**2+(mpf(kap)*mp.sin(touch))**2); d=mpf(n)*mpf('1e-9')/speed
    if d>r2/20: continue
    t2=touch-sg*(r2+d) if fam=='in' else touch+sg*(r2+d)
    def circ(t,r):
        m=at(t); A=add(mul(m,mp.cos(r)),mul(unit(cross(m,V(1,0,0) if abs(m[0])<0.7 else V(0,1,0))),mp.sin(r))); return Arc(A,A,m,full=True,flip=rng.random()<.5)
    h=reverse([[circ(t2,r2)]])[0]; m1,m2=at(th),at(t2)
    if fam=='in': loops=[[circ(th,r)],h]; held=[p for p in(NP,SP) if dot(p,m1)>mp.cos(r) and dot(p,m2)<mp.cos(r2)]
    else: loops=reverse([[circ(th,r)]])+[h]; held=[p for p in(NP,SP) if dot(p,m1)<mp.cos(r) and dot(p,m2)<mp.cos(r2)]
    print(line('%s:%d:short:%g:%g:%d:%.3g:%.3g'%(fam,i,kap,a,n,float(r),float(q)),pl,loops,held)); i+=1
