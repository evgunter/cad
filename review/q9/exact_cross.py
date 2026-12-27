"""In 40 digits: where does span a cross span b's carrier within b's sweep, and how far is
each crossing from the shared corner. usage: exact_cross.py <prefix> <id> [samples]"""
import sys, json
import mpmath as mp
from geo import Seg
from exact import mpt
mp.mp.dps = 40

def foot(b, p, n=4000):
    """The share of b nearest p, by sampling then golden polish, and the distance."""
    best = min(range(n + 1), key=lambda i: (lambda q: (q[0] - p[0]) ** 2 + (q[1] - p[1]) ** 2)(mpt(b, mp.mpf(i) / n)))
    lo, hi = max(best - 1, 0) / mp.mpf(n), min(best + 1, n) / mp.mpf(n)
    f = lambda t: (lambda q: (q[0] - p[0]) ** 2 + (q[1] - p[1]) ** 2)(mpt(b, t))
    for _ in range(120):
        m1, m2 = lo + (hi - lo) / 3, hi - (hi - lo) / 3
        if f(m1) < f(m2): hi = m2
        else: lo = m1
    t = (lo + hi) / 2
    return t, mp.sqrt(f(t))

def side(b, p):
    """Which side of b's carrier p is on, at its foot: the cross of the tangent and the offset."""
    t, d = foot(b, p)
    h = mp.mpf(10) ** -25
    q0, q1 = mpt(b, t - h), mpt(b, t + h); q = mpt(b, t)
    return mp.sign((q1[0] - q0[0]) * (p[1] - q[1]) - (q1[1] - q0[1]) * (p[0] - q[0])), d, t

if __name__ == '__main__':
    prefix, cid = sys.argv[1], sys.argv[2]; n = int(sys.argv[3]) if len(sys.argv) > 3 else 400
    for line in open(prefix + '.meta'):
        m = json.loads(line)
        if m['id'] == cid: break
    a, b = Seg(*m['a']), Seg(*m['b']); eps = mp.mpf(m['eps'])
    shared = [] if m['shared'] == '-' else m['shared'].split('+')
    ends = [0 if w[0] == 'S' else 1 for w in shared]
    # shares of a crowded near both ends
    ss = sorted(set([mp.mpf(i) / n for i in range(n + 1)] + [mp.mpf(10) ** -k for k in range(1, 14)] + [1 - mp.mpf(10) ** -k for k in range(1, 14)]))
    prev = None
    for s in ss:
        p = mpt(a, s); sg, d, t = side(b, p)
        corner = min([mp.sqrt(sum((x - y) ** 2 for x, y in zip(p, mpt(a, e)))) for e in ends] or [mp.inf])
        if prev is not None and sg != prev[0] and sg != 0 and prev[0] != 0:
            print('side changes between shares %s and %s of a: %s eps and %s eps off b (b shares %s, %s), %s eps from the corner' % (
                mp.nstr(prev[1], 10), mp.nstr(s, 10), mp.nstr(prev[2] / eps, 6), mp.nstr(d / eps, 6), mp.nstr(prev[3], 8), mp.nstr(t, 8), mp.nstr(corner / eps, 8)))
        prev = (sg, s, d, t)
    print('done')
