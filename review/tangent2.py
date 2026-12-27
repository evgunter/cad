"""python3 tangent2.py SEED COUNT: as tangent.py, the two circles anywhere; the gap in the world by search."""
import sys
src=open('apartgen.py').read().split('def crosses')[0]; count=int(sys.argv[2]); exec(src); rv=lambda:unit(V(*[rng.gauss(0,1) for _ in range(3)]))
i=0
while i<count:
    kap=rng.choice([0.01,0.1,1.0,1.5,10.0,100.0]); a=rng.choice([0.05,0.2,1.0,1.0]); pl=Place(a,kap); S=np.array([a,a,a*kap])
    c=rv(); e=unit(cross(c,rv())); r=mpf(10**rng.uniform(-1.5,0.1)); fam=rng.choice(['in','out']); q=mpf(rng.choice([0.05,0.3,0.6,0.9]) if fam=='in' else rng.uniform(0.05,1)); r2=r*q
    circ=lambda m,r:(lambda t:Arc(t,t,m,full=True))(add(mul(m,mp.cos(r)),mul(unit(cross(m,V(1,0,0) if abs(m[0])<0.7 else V(0,1,0))),mp.sin(r))))
    at=lambda D:add(mul(c,mp.cos(D)),mul(e,mp.sin(D)))
    Dt=r-r2 if fam=='in' else r+r2; sg=-1 if fam=='in' else 1; n=rng.choice([12,20,50]); want=1e-9*n; d=mpf(want/a); ok=False
    for _ in range(6):
        now=least(circ(c,r),circ(at(Dt+sg*d),r2),S,81)
        if abs(now/want-1)<0.02: ok=True; break
        d*=mpf(want/now)
        if d>r2: break
    if not ok: continue
    h=reverse([[circ(at(Dt+sg*d),r2)]])[0]; ms=[(c,r),(at(Dt+sg*d),r2)]
    if fam=='in': loops=[[circ(c,r)],h]; held=[p for p in(NP,SP) if dot(p,c)>mp.cos(r) and dot(p,ms[1][0])<mp.cos(r2)]
    else: loops=reverse([[circ(c,r)]])+[h]; held=[p for p in(NP,SP) if all(dot(p,m)<mp.cos(x) for m,x in ms)]
    print(line('%s:%d:short:%g:%g:%.4g:%.3g:%.3g'%(fam,i,kap,a,now*1e9,float(r),float(q)),pl,loops,held),flush=True); i+=1
