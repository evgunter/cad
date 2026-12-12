#!/usr/bin/env python3
import sys, json, random, math
sys.path.insert(0, '/home/user/review-scratch')
from gen import design, K
eps = float(sys.argv[1]); out = sys.argv[2]; N = int(sys.argv[3]); random.seed(int(sys.argv[4]) if len(sys.argv) > 4 else 7)
bodies = []
lu = lambda a, b: math.exp(random.uniform(math.log(a), math.log(b)))
while len(bodies) < N:
    r = random.choice([1e-3, 1.0, 1.0, 30.0, 1e3])
    def leg():
        t = random.choice('NNNOL')
        if t == 'N': return t, lu(3*K*eps, 0.9*r) if random.random() < 0.8 else random.choice([1.2*K*eps, 0.5*K*eps, 0.3*eps])
        if t == 'O': return t, lu(0.05*r, 20*r)
        return t, 0
    (ti, vi), (to, vo) = leg(), leg()
    if ti == 'L' and to == 'L': continue
    def run(t, v):
        R = r+v if t == 'N' else (v if t == 'O' else r)
        m = random.random()
        if m < 0.6: return lu(0.3*K*eps, 1.5*R)
        W = K*eps*R/v if (t == 'N' and v > 0) else K*eps
        return min(lu(0.02*W, 30*W), 2.5*R)
    phi = random.uniform(-3.1, 3.1); far = random.random() < 0.3
    tx, ty = ((random.uniform(-900, 900), random.uniform(-900, 900)) if (far and r <= 30) else (random.uniform(-2, 2), random.uniform(-2, 2)))
    d = dict(tin=ti, vin=vi, tout=to, vout=vo, sigma=random.choice([1, -1]), r=r, a1=random.uniform(0, 6.28), da=random.uniform(0.2, 2.9),
             run_in=run(ti, vi), run_out=run(to, vo), phi=phi, tx=tx, ty=ty, frame='R', fam='rand', vary='rand')
    try: line, o = design(d)
    except Exception as e: continue
    bodies.append((line, d, o))
with open(out+'.bodies', 'w') as fb, open(out+'.jsonl', 'w') as fj:
    for line, dd, o in bodies:
        fb.write(line+'\n'); fj.write(json.dumps(dict(d=dd, o=o), default=float)+'\n')
