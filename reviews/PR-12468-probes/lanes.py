"""Interval widths and containment, Dual against main and a central
difference, and swept arcs from sweep 1e-8 to a hair under a turn."""
import random, math
from mpmath import mpf, sqrt, pi
from drive import *
def head(r): return f'S {f(r.uniform(-900,900))} {f(r.uniform(-900,900))} A {f(r.uniform(0,6.2),5)}'
def rep(s, n):
    def g(r):
        p = head(r) + ''.join(s(r, k) for k in range(n))
        return p + (' L 1.5' if p.split()[-2] == 'U' else ' G L 1.5')
    return g
rl = lambda r: r.choice(['RL', 'RR'])
I = [
 ('lines, no box', rep(lambda r,k: f' L {f(r.uniform(1,40))} U {f(r.uniform(.3,1.5),4)}', 8)),
 ('one arc, no box', rep(lambda r,k: f' {rl(r)} {f(r.uniform(.5,200))} {f(r.uniform(.1,6.2),4)}', 1)),
 ('8 arcs, no box', rep(lambda r,k: f'{" G" if k else ""} {rl(r)} {f(r.uniform(.5,20))} {f(r.uniform(.1,6.2),4)}', 8)),
 ('one arc, sweep box', rep(lambda r,k: f' {rl(r)} {f(r.uniform(1,20))} ~{f(r.uniform(.1,6.2),4)}', 1)),
 ('one arc, sweep box, along x', lambda r: f'S 0 0 W 1 0 RL 10 ~{f(r.uniform(.1,6.2),4)}'),
 ('one arc, radius box', rep(lambda r,k: f' {rl(r)} ~{f(r.uniform(1,20))} {f(r.uniform(.1,6.2),4)}', 1)),
 ('start box, 1 arc', lambda r: f'S ~{f(r.uniform(-9,9))} ~0.5 A {f(r.uniform(0,6),4)} RL {f(r.uniform(1,20))} {f(r.uniform(.1,6.2),4)}'),
 ('start box, 6 arcs', lambda r: f'S ~{f(r.uniform(-9,9))} ~0.5 A {f(r.uniform(0,6),4)}' + ' G'.join(f' RL {f(r.uniform(1,20))} {f(r.uniform(.1,1.2),4)}' for _ in range(6))),
 ('length box, 6 legs', rep(lambda r,k: f' L ~{f(r.uniform(1,40))} U {f(r.uniform(.3,1.5),4)}', 6)),
 ('height box', lambda r: f'S 0 ~600.5 W 1 0.3 L {f(r.uniform(1,40))} G Y {f(r.uniform(650,700))}'),
]
w = lambda o: [d(o[1])-d(o[0]), d(o[3])-d(o[2])]
print('INTERVAL: last corner, widths head/base (x,y worst of each), truths missed')
for name, g in I:
    r = random.Random(3); L = [g(r) for _ in range(80)]; T = [exact(p) for p in L]; miss = {}; W = {}
    for t in ('base', 'rev'):
        o = probe(t, ['q|'+p for p in L], MODE='box'); miss[t] = 0; W[t] = []
        for x, q in zip(o, T):
            if x[0] in ('ERR', 'inf'): W[t].append(None); continue
            W[t].append(w(x)); miss[t] += not (d(x[0]) <= q[0] <= d(x[1]) and d(x[2]) <= q[1] <= d(x[3]))
    R = [(max(b)/max(a), max(a), max(b), p) for a, b, p in zip(W['base'], W['rev'], L) if a and b]
    c = [max(b[i]/a[i] for i in (0,1) if a[i] > 0) for a, b in zip(W['base'], W['rev']) if a and b]
    m = max(R); print(f"{name:28} n {len(R)} ERR {W['base'].count(None)}/{W['rev'].count(None)} ratio of widest side: median {sorted(x[0] for x in R)[len(R)//2]:.3g} worst {m[0]:.3g} ({m[1]:.2e}->{m[2]:.2e}); any one side worst {max(c):.3g}; missed {miss['base']}/{miss['rev']}")
print('DUAL: derivative in one written number, head and base against a 200-bit central difference (relative)')
D = [
 ('sweep', lambda r: head(r)+f' {rl(r)} {f(r.uniform(1,900))} ~{f(r.uniform(.001,6.2),4)} U 0.5 L 2'),
 ('radius', lambda r: head(r)+f' {rl(r)} ~{f(r.uniform(1,900))} {f(r.uniform(.001,6.2),4)} U 0.5 L 2'),
 ('heading', lambda r: f'S 1 600 A ~{f(r.uniform(0,6),4)} RL {f(r.uniform(1,900))} {f(r.uniform(.001,6.2),4)} U 0.5 L 2'),
 ('height to, twice', lambda r: f'S 1 600.5 W 1 0.01 L 30 G Y ~601.3 U 0.2 L 3 U -0.3 Y 601.1 U 0.5 L 4'),
 ('start y, then height', lambda r: f'S 1 ~600.5 W 1 0.01 L {f(r.uniform(3,30))} G Y 601.3 U 0.2 L 3'),
 ('length, then height', lambda r: f'S 1 600.5 W 1 0.01 L ~{f(r.uniform(3,30))} U 0.3 Y 631.3 U 0.2 L 3'),
]
for name, g in D:
    r = random.Random(5); L = [g(r) for _ in range(60)]; h = mpf(2)**-60; E = {}
    for t in ('base', 'rev'):
        o = probe(t, ['q|'+p for p in L], MODE='dual'); e = 0.
        for p, x in zip(L, o):
            a, b = exact(p, h), exact(p, -h); dd = [(a[i]-b[i])/(2*h) for i in (0,1)]
            s = sqrt(dd[0]**2+dd[1]**2); e = max(e, float(max(abs(mpf(d(x[1]))-dd[0]), abs(mpf(d(x[3]))-dd[1]))/max(s, 1)))
        E[t] = e
    print(f"{name:24} base {E['base']:.1e} head {E['rev']:.1e}")
print('SWEPT ARC from (0,0) along +x: worst end error / its displacement, and in metres')
for lo, hi in ((1e-7,1e-6),(1e-4,1e-3),(.1,3),(3.1,3.2),(3.3,6.2),(6.27,6.2831)):
    for R in (1e-2 if lo>1e-3 else 1., 1., 900.):
        r = random.Random(11); L = [f"S 0 0 W 1 0 RL {r.uniform(R/2,R)!r} {r.uniform(lo,hi)!r}" for _ in range(200)]; T = [exact(p) for p in L]; s = f'sweep {lo:g}..{hi:g} r~{R:g}: '
        for t in ('base','rev'):
            o = probe(t, ['q|'+p for p in L]); er = [(float(sqrt((mpf(d(x[0]))-q[0])**2+(mpf(d(x[1]))-q[1])**2)), float(sqrt(q[0]**2+q[1]**2))) for x, q in zip(o, T) if x[0] != 'ERR']
            s += f"{t} n {len(er)} {max((a/b for a,b in er), default=0):.1e} {max((a for a,b in er), default=0):.1e}  "
        print(s)
