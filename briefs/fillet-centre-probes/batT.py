#!/usr/bin/env python3
# The "second lever": two offset circles crossing near tangency, both rho decided, gap just past its band.
import sys, json, math
sys.path.insert(0, '/home/user/review-scratch')
from gen import design, K
eps = float(sys.argv[1]); out = sys.argv[2]
frames = {'A': (0, 0, 0), 'B': (0, 0.39, 0.11), 'C': (0, 500, -300), 'D': (0.7, 0, 0), 'E': (2.3, 900, -900), 'F': (-1.1, 0.02, 3.0)}
bodies = []
for r, rho in ((30.0, 30.0), (1.0, 1.0), (1.0, 0.01)):
    R = r + rho
    for gk in (3, 30, 300):
        g = gk*K*eps
        da = math.pi - 2*math.sqrt(g/rho)
        for run in (30*K*eps, 1e3*eps, 1e4*eps, 1e5*eps, 1e6*eps, 0.05*R):
            for fr, (phi, tx, ty) in frames.items():
                d = dict(tin='N', vin=rho, tout='N', vout=rho, sigma=1, r=r, a1=0.4, da=da, run_in=0.05*R, run_out=run, phi=phi, tx=tx, ty=ty, frame=fr, fam='tangent-offsets g=%dKeps' % gk, vary='out')
                line, o = design(d); bodies.append((line, d, o))
with open(out+'.bodies', 'w') as fb, open(out+'.jsonl', 'w') as fj:
    for line, dd, o in bodies:
        fb.write(line+'\n'); fj.write(json.dumps(dict(d=dd, o=o), default=float)+'\n')
print(len(bodies))
