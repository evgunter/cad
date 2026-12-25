# Reads dump lines; the exact distance of the stored run from the stored plane, at 60 digits.
import sys, struct
from mpmath import mp, mpf, cos, sin, atan2, pi, floor, ceil, sqrt
mp.dps = 60
f = lambda h: mpf(struct.unpack('>d', bytes.fromhex(h))[0])
eps = mpf(sys.argv[1])
from collections import Counter
cnt = Counter(); worst = mpf('inf'); shown = 0
for line in sys.stdin:
    w = line.split(); x = [f(h) for h in w[:21]]
    old, oldn, new, newn, bo, bn, by = w[21:]
    c, A, u, a, b, h, run, o, n = x[0:3], x[3:6], x[6:9], x[9], x[10], x[11:13], x[13:15], x[15:18], x[18:21]
    v = [A[1]*u[2]-A[2]*u[1], A[2]*u[0]-A[0]*u[2], A[0]*u[1]-A[1]*u[0]]
    dot = lambda p, q: sum(i*j for i, j in zip(p, q))
    held = not (h[0] == 0 and h[1] == 0)
    p, q = a*dot(u, n), b*dot(v, n)
    k0 = dot([i-j for i, j in zip(c, o)], n)
    if held:
        k0 -= p*h[0] + q*h[1]
        # the anomaly turns the pair
        p, q = p*h[0] + q*h[1], q*h[0] - p*h[1]
    t0, t1 = min(run), max(run)
    ht = lambda t: p*cos(t) + q*sin(t) + k0
    hs = [ht(t0), ht(t1)]
    if p or q:
        cr = atan2(q, p); R = sqrt(p*p+q*q)
        k = ceil((t0-cr)/pi)
        for _ in range(3):
            if cr + k*pi <= t1: hs.append(k0 + (R if int(k) % 2 == 0 else -R))
            k += 1
    lo, hi = min(hs), max(hs)
    d = max(lo, -hi)
    cnt[(old, new)] += 1
    size = max(a, b)
    if new == 'Apart0':
        if d <= eps:
            cnt['WRONG'] += 1
            if shown < 15: shown += 1; print('WRONG clear', mp.nstr(d, 8), 'old', old, 'a,b', mp.nstr(a, 5), mp.nstr(b, 5), 'held', held, 'c', mp.nstr(max(map(abs, c)), 4), 'o', mp.nstr(max(map(abs, o)), 4), 'run', mp.nstr(t0, 5), mp.nstr(t1-t0, 5))
        if d <= 10*eps: cnt['clear short of K eps'] += 1; worst = min(worst, d/eps)
    if old == 'Apart0' and d <= eps: cnt['MAIN wrong'] += 1
    if new != 'Apart0' and d > 10*eps:
        cnt['past K eps, not clear'] += 1
        if d > 11*eps:
            cnt['past 1.1 K eps, not clear'] += 1
            if shown < 15: shown += 1; print('missed', mp.nstr(d/eps, 8), old, new, mp.nstr(a, 5), mp.nstr(b, 5), held, mp.nstr(t0, 5), mp.nstr(t1-t0, 5))
    if old != 'refused' and new == 'refused':
        cnt['LOST'] += 1; print('LOST', mp.nstr(d/eps, 8), old, a, b, held, run)
    if old not in ('refused', new) and not (old.endswith('0') and new == 'Apart0'): print('TURNED', old, new, mp.nstr(d/eps, 8))
    B = lambda s: s.split(':')[1] == '0' and not s.startswith('refused')
    cnt[('box closed main,head', B(bo), B(bn))] += 1
    if B(bo) and not B(bn) and shown < 15: shown += 1; print('BOX LOST', bo, bn, mp.nstr(d/eps, 6), mp.nstr(a, 5), mp.nstr(b, 5), held)
print('least clear, in eps', mp.nstr(worst, 8))
for k, n in sorted(cnt.items(), key=str): print(n, k)
