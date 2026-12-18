#!/usr/bin/env python3
# The other crossing: a leg's end whose landed centre stands near the offset curves' OTHER crossing.
import sys, json, math
sys.path.insert(0, '/home/user/review-scratch')
from gen import design, K, u, add, sub, mul, norm, dot, perp
from mpmath import mpf, cos, sin, atan2, pi, mp
eps = float(sys.argv[1]); out = sys.argv[2]
bodies = []
def mirror_run(r, rho1, rho2, a1, da, side):
    r = mpf(r); P = (mpf('0.3')*r, mpf('-0.2')*r)
    a = [mpf(a1), mpf(a1)+mpf(da)]
    O = [sub(P, mul(u(a[0]), mpf(rho1))), sub(P, mul(u(a[1]), mpf(rho2)))]
    e = sub(O[1], O[0]); e = mul(e, 1/norm(e)); w = sub(P, O[0])
    Pm = add(O[0], sub(mul(e, 2*dot(w, e)), w))          # P reflected across the line of centres
    k = 0 if side == 'in' else 1
    R = r + mpf([rho1, rho2][k])
    d0 = sub(P, O[k]); d1 = sub(Pm, O[k])
    ang = atan2(d0[0]*d1[1]-d0[1]*d1[0], dot(d0, d1))   # ccw angle from P's spoke to P''s
    ang = -ang if k == 0 else ang                        # the leg's end stands before the joint (in) / after (out)
    return float(ang*R), float(norm(sub(P, Pm)))
for r in (1.0,):
    for (rho1, rho2) in ((0.5, 0.3), (0.3, 0.5), (0.05, 0.03), (0.03, 0.2), (2e-3, 1e-3)):
        for da in (0.3, 1.0, 1.4):
            for side in ('in', 'out'):
                run_star, spread = mirror_run(r, rho1, rho2, 0.4, da, side)
                if run_star <= 0: continue
                rho = rho1 if side == 'in' else rho2; R = r + rho; s = math.sin(da)
                for c in (-30, -3, 0.3, 3, 30, 300):       # the clearance the landed centre would read, in eps
                    x = c*eps*R/(rho*s)
                    run = run_star - x
                    other = 0.3*(r+ (rho2 if side == 'in' else rho1))
                    d = dict(tin='N', vin=rho1, tout='N', vout=rho2, sigma=1, r=r, a1=0.4, da=da,
                             run_in=run if side == 'in' else other, run_out=other if side == 'in' else run,
                             phi=0, tx=0, ty=0, frame='A', fam='other-crossing', vary=side, c=c, run_star=run_star, spread=spread)
                    line, o = design(d); bodies.append((line, d, o))
with open(out+'.bodies', 'w') as fb, open(out+'.jsonl', 'w') as fj:
    for line, dd, o in bodies:
        fb.write(line+'\n'); fj.write(json.dumps(dict(d=dd, o=o), default=float)+'\n')
print(len(bodies))
