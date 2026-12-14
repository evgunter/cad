#!/usr/bin/env python3
"""Review lane r1 (second delta): how much rounding the residual's f64
value actually carries on a fixture, against the lengths `L` could be.

For each fixture of a dump (plane, cylinder, sphere: the residual as
`implicit_residual` writes it is rational), the residual is evaluated in
f64 (de Boor in floats, then the same formula) and exactly, at 60
parameters about the exact root. The worst error is printed in units of
`u` times: the session box (1000 m), the per-coordinate sum
`max_i(|P_i| + |O_i|)` the head reads, and the per-coordinate larger
`max_i max(|P_i|, |O_i|)`. The admission floor is 16 units of u·box."""
import sys, math, re
sys.path.insert(0, __file__.rsplit('/', 1)[0])
import oracle
from fractions import Fraction as F
U = 2.0**-53

def fpoint(fx, t):
    p = fx.p; Uk = fx.Uf; n = len(fx.cf) - 1
    k = p
    while k < n and not (Uk[k] <= t < Uk[k+1]): k += 1
    if t >= Uk[n+1]: k = n
    d = [[c[0]*w, c[1]*w, c[2]*w, w] for c, w in zip(fx.cf[k-p:k+1], fx.wf[k-p:k+1])]
    for r in range(1, p+1):
        for j in range(p, r-1, -1):
            i = j + k - p
            al = (t - Uk[i]) / (Uk[i+p-r+1] - Uk[i])
            d[j] = [(1-al)*d[j-1][c] + al*d[j][c] for c in range(4)]
    x, y, z, w = d[p]
    return [x/w, y/w, z/w]

def fres(fx, t):
    p = fpoint(fx, t); o = [float(x) for x in fx.o]; a = [float(x) for x in fx.a]
    q = [p[i]-o[i] for i in range(3)]
    h = q[0]*a[0] + q[1]*a[1] + q[2]*a[2]
    if fx.kind == 'plane': return h
    R = float(fx.R)
    if fx.kind == 'sphere': return (q[0]*q[0]+q[1]*q[1]+q[2]*q[2] - R*R) / (2*R)
    w = [q[i]-a[i]*h for i in range(3)]
    return (w[0]*w[0]+w[1]*w[1]+w[2]*w[2] - R*R) / (2*R)

def xres(fx, t):
    p = fx.point(t); q = [p[i]-fx.o[i] for i in range(3)]
    h = sum(q[i]*fx.a[i] for i in range(3))
    if fx.kind == 'plane': return h
    if fx.kind == 'sphere': return (sum(x*x for x in q) - fx.R*fx.R) / (2*fx.R)
    w = [q[i]-fx.a[i]*h for i in range(3)]
    return (sum(x*x for x in w) - fx.R*fx.R) / (2*fx.R)

rows = []
pat = re.compile(sys.argv[2]) if len(sys.argv) > 2 else None
for line in open(sys.argv[1]):
    if not line.startswith('FX|'): continue
    fx = oracle.Fx(line.rstrip('\n').split('|'))
    if fx.kind not in ('plane', 'cylinder', 'sphere') or (pat and not pat.search(fx.label)): continue
    s0, s1 = fx.side(fx.span[0]), fx.side(fx.span[1])
    if s0*s1 >= 0: continue
    e = oracle.exact_bracket(fx, fx.span[0], fx.span[1])
    worst = 0.0
    for i in range(-30, 30):
        t = min(max(e[0] + i * 1e-7 * (fx.span[1]-fx.span[0]), fx.span[0]), fx.span[1])
        worst = max(worst, abs(F(fres(fx, t)) - xres(fx, t)))
    worst = float(worst)
    o = [abs(float(x)) for x in fx.o]
    pm = [max(abs(c[i]) for c in fx.cf) for i in range(3)]
    Lsum = max(max(pm[i] + o[i] for i in range(3)), float(fx.R))
    Lmax = max(max(max(pm[i], o[i]) for i in range(3)), float(fx.R))
    rows.append((worst/(U*1000), worst/(U*Lsum), worst/(U*Lmax), Lsum, Lmax, fx.p, fx.label))
rows.sort(reverse=True)
print(f"{'err/(u·box)':>12} {'err/(u·Lsum)':>13} {'err/(u·Lmax)':>13} {'Lsum':>8} {'Lmax':>8} deg label")
for r in rows[:int(sys.argv[3]) if len(sys.argv) > 3 else 12]:
    print(f"{r[0]:12.3g} {r[1]:13.3g} {r[2]:13.3g} {r[3]:8.4g} {r[4]:8.4g} {r[5]:3d} {r[6][:60]}")
inbox = [r for r in rows if r[4] <= 1000 < r[3]]
print(f"fixtures: {len(rows)}; in the box by each coordinate (Lmax <= 1000) yet past it by the sum: {len(inbox)}; their worst err/(u·box): {max((r[0] for r in inbox), default=0):.3g}; worst over all with Lmax <= 1000: {max((r[0] for r in rows if r[4] <= 1000), default=0):.3g}")
