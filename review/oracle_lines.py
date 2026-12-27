"""Reads lines.txt (review_h7::dump_lines): `k` is the line's offset from a tangent
line in eps, exact as its distance (out) and its greatest depth (in)."""
import sys
from mpmath import mp, mpf, sqrt
from collections import Counter
mp.dps = 50
eps = mpf(sys.argv[2])
def dot(a, b): return sum(x*y for x, y in zip(a, b))
def sub(a, b): return [x-y for x, y in zip(a, b)]
def unit(a):
    n = sqrt(dot(a, a)); return [x/n for x in a]
tab, odd, worst = Counter(), [], {}
def bucket(k):
    for lo, hi in ((-1e300, -20.001), (-20.001, -10), (-10, -1), (-1, 0), (0, 1), (1, 10), (10, 20.001), (20.001, 1e300)):
        if lo <= k < hi: return f'{max(lo,-99):7.1f}..{min(hi,99):5.1f}'
for no, line in enumerate(open(sys.argv[1])):
    head, got, boxed = line.split('|')
    f = [float(x) for x in head.split()]
    v = [mpf(x) for x in f]
    a, c, o, ax, lo, ld, t1 = v[0], v[1], v[2:5], unit(v[5:8]), v[8:11], v[11:14], v[14]
    k = f[15]
    w = sub(lo, o); wh, dh = dot(w, ax), dot(ld, ax)
    wp, dp = [x-wh*y for x, y in zip(w, ax)], [x-dh*y for x, y in zip(ld, ax)]
    A = dot(dp, dp)/a**2+dh*dh/c**2; Bq = dot(wp, dp)/a**2+wh*dh/c**2; C = dot(wp, wp)/a**2+wh*wh/c**2-1
    D = Bq*Bq-A*C
    roots = [] if D < 0 else [(-Bq-sqrt(D))/A, (-Bq+sqrt(D))/A]
    inside = [r for r in roots if 0 <= r <= t1]
    size = max(a, c) + max(abs(x) for x in o) + max(abs(x) for x in lo) + t1
    rk = float(16*mpf(2)**-53*size/eps)
    for lane, g in (('f64', got.split()), ('box', boxed.split())):
        if g == ['-']: continue
        res = g[0] + (g[1] if g[0] != 'Ref' else '')
        # a touch's vertex past the span reads no meeting
        tab[lane, bucket(k), res] += 1
        if g[0] == 'Ref':
            if (abs(k) > 10+rk) : odd.append((lane, no, k, 'refused', f[0], f[1], g[1][:110]))
            continue
        if g[0] == 'T':
            if abs(k) > 1+rk: odd.append((lane, no, k, 'TOUCH', f[0], f[1]))
            continue
        n = int(g[1])
        if n != len(inside):
            near = min([abs(x) for r in roots for x in (r, r-t1)] or [mpf(9)])
            odd.append((lane, no, k, f'COUNT {n} for {len(inside)}', f[0], f[1], float(near/eps)))
            continue
        for i, r in enumerate(inside):
            lo_, hi_ = mpf(float(g[2+3*i])), mpf(float(g[3+3*i]))
            off = max(lo_-r, r-hi_, 0)
            if lane == 'box' and off > 0: odd.append((lane, no, k, 'BOX MISSES ROOT', float(off)))
            wide = hi_-lo_
            for nm, x in (('off', off), ('wide', wide)):
                if x > worst.get((lane, nm), (0,))[0]: worst[lane, nm] = (x, no, k, f[0], f[1], float(size))
            # how far off the surface the root is
            p = [x+lo_*y for x, y in zip(w, ld)]; hh = dot(p, ax); rr = sqrt(max(dot(p, p)-hh*hh, 0))
            lev = sqrt((rr/a)**2+(hh/c)**2); rate = sqrt((rr/a**2)**2+(hh/c**2)**2)/lev
            s = abs((lev-1)/rate)/size/mpf(2)**-53
            if s > worst.get((lane, 'surface ulps'), (0,))[0]: worst[lane, 'surface ulps'] = (s, no, k, f[0], f[1], float(size))
for k, n in sorted(tab.items()): print(n, k)
print('odd', len(odd), Counter((o[0], o[3].split()[0]) for o in odd))
seen = Counter()
for o in odd:
    seen[o[0], o[3].split()[0]] += 1
    if seen[o[0], o[3].split()[0]] <= 12: print(o)
for k, w in worst.items(): print(k, [float(x) for x in w])
