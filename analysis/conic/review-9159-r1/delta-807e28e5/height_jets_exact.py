#!/usr/bin/env python3
"""review-9159-r1 delta: height jets of oracle_dump's output against the exact
stated curve, doubles read from their bits; prints every ratio over 0.9."""
import sys, struct
from mpmath import mp, mpf, sin, cos
mp.dps = 60
def m(hx): return mpf(struct.unpack('>d', bytes.fromhex(hx))[0])
def v3(t, i): return [m(t[i]), m(t[i+1]), m(t[i+2])]
dot = lambda a, b: sum(x*y for x, y in zip(a, b))
K, N = int(sys.argv[2]), int(sys.argv[3])
skip = True; worst = 0; over = 0; total = 0; top = []
for line in open(sys.argv[1]):
    t = line.split()
    if t[1] == 'STORED':
        skip = int(t[0][1:]) % N != K
        if skip: continue
        A = v3(t, 2); u = v3(t, 8); v = v3(t, 11); a = m(t[14]); b = m(t[15]); c0 = m(t[16]); s0 = m(t[17]); eid = t[0]
        continue
    if skip or t[1] != 'H': continue
    if t[4] == 'ARGS': o = v3(t, 5); n = v3(t, 8); continue
    if t[4] != 'JET': continue
    tt = m(t[5]); d = 2*sin(tt/2)**2; s = sin(tt)
    ku = -(c0*d + s0*s); kv = c0*s - s0*d
    S = s0*cos(tt) + c0*sin(tt); C = c0*cos(tt) - s0*sin(tt)
    P = [A[i] + u[i]*a*ku + v[i]*b*kv for i in range(3)]
    D1 = [-u[i]*a*S + v[i]*b*C for i in range(3)]; D2 = [-u[i]*a*C - v[i]*b*S for i in range(3)]
    ex = [dot([P[i]-o[i] for i in range(3)], n), dot(D1, n), dot(D2, n), -dot(D1, n)]
    for k in range(4):
        val = m(t[6+2*k]); err = m(t[7+2*k]); total += 1
        dd = abs(val - ex[k])
        r = dd/err if err > 0 else (mpf(0) if dd == 0 else mpf('inf'))
        if r > 1: over += 1
        if r > 0.9: top.append((float(r), f"{eid} n{t[2]} o{t[3]} t={float(tt):g} jet[{k}] b/a={float(b/a):g} c0={float(c0):.3g} val={float(val):.3e} err={float(err):.3e}"))
        worst = max(worst, r)
top.sort(reverse=True)
print(f"entries {total}, over the bound {over}, worst {float(worst):.12g}")
for r, w in top[:14]: print(f"  {r:.12g}  {w}")
