#!/usr/bin/env python3
# Sweeps from very small to nearly a half turn, six frames.
import sys, json, math
sys.path.insert(0, '/home/user/review-scratch')
from gen import design, K
eps = float(sys.argv[1]); out = sys.argv[2]
frames = {'A': (0, 0, 0), 'B': (0, 0.39, 0.11), 'C': (0, 500, -300), 'D': (0.7, 0, 0), 'E': (2.3, 900, -900), 'F': (-1.1, 0.02, 3.0)}
bodies = []
das = [3e-5, 1e-3, 1e-2, 0.1, 0.5, 1.2, math.pi-0.6, math.pi-0.45, math.pi-0.38, math.pi-0.3, math.pi-0.1, math.pi-0.01, math.pi-1e-3]
for r in (1.0, 0.01):
    for (ti, vi, to, vo) in (('N', 0.5*r, 'N', 0.3*r), ('O', 1.5*r, 'O', 0.7*r), ('N', 0.5*r, 'L', 0), ('L', 0, 'O', 0.7*r), ('O', 1.5*r, 'N', 0.3*r), ('N', 0.02*r, 'N', 0.5*r)):
        for da in das:
            s = math.sin(da) if da < math.pi/2 else 1.0
            for side in ('in', 'out'):
                t, v = (ti, vi) if side == 'in' else (to, vo)
                R = r+v if t == 'N' else (v if t == 'O' else r); rho = v if t == 'N' else (R+r if t == 'O' else None)
                W = K*eps/s * (R/rho if rho else 1.0)
                oR = (r+vo if to == 'N' else (vo if to == 'O' else r)) if side == 'in' else (r+vi if ti == 'N' else (vi if ti == 'O' else r))
                for wk in (30, 3, 0.4, 0.03, 0):
                    run = min(wk*W, 0.6*R)
                    for fr, (phi, tx, ty) in frames.items():
                        d = dict(tin=ti, vin=vi, tout=to, vout=vo, sigma=1, r=r, a1=0.4, da=da, run_in=run if side == 'in' else 0.2*oR, run_out=0.2*oR if side == 'in' else run,
                                 phi=phi, tx=tx, ty=ty, frame=fr, fam='sweep %s%s da=%.5g' % (ti, to, da), vary=side, wk=wk)
                        try: line, o = design(d)
                        except Exception as e: line, o = None, None
                        if line is None: line, o = 'AA 0 0 1 0 0 0 0 0 1 0 0'.replace(' 0', ' 0000000000000000'), {}
                        bodies.append((line, d, o))
with open(out+'.bodies', 'w') as fb, open(out+'.jsonl', 'w') as fj:
    for line, dd, o in bodies:
        fb.write(line+'\n'); fj.write(json.dumps(dict(d=dd, o=o), default=float)+'\n')
print(len(bodies))
