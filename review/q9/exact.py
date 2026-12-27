"""A second look at one case in 40 digits: the least way between the two spans past
what they share, found in float64 and polished in mpmath. usage: exact.py <prefix> <id>"""
import sys, json, math
import numpy as np, mpmath as mp
from geo import Seg, shares
mp.mp.dps = 40

def mpt(seg, s):
    """The carrier's point at share s, in mpmath, from the stored f64 numbers."""
    v = [mp.mpf(x) for x in seg.v]; s = mp.mpf(s)
    if seg.kind == 'L':
        d = [v[2] - v[0], v[3] - v[1]]; l = mp.sqrt(d[0] ** 2 + d[1] ** 2)
        # the kernel's line: from its start along the chord for the chord's length
        return [v[0] + s * d[0], v[1] + s * d[1]]
    if seg.kind == 'A':
        u = [v[0] - v[4], v[1] - v[5]]; n = mp.sqrt(u[0] ** 2 + u[1] ** 2); u = [u[0] / n, u[1] / n]
        th = s * v[7]; r = v[6]
        return [v[4] + r * (mp.cos(th) * u[0] - mp.sin(th) * u[1]), v[5] + r * (mp.cos(th) * u[1] + mp.sin(th) * u[0])]
    t = v[6]; U = [mp.cos(t), mp.sin(t)]; W = [-U[1], U[0]]
    la = [v[0] - v[4], v[1] - v[5]]
    E0 = mp.atan2((la[0] * W[0] + la[1] * W[1]) / v[8], (la[0] * U[0] + la[1] * U[1]) / v[7])
    E = E0 + s * v[9]
    return [v[4] + v[7] * mp.cos(E) * U[0] + v[8] * mp.sin(E) * W[0], v[5] + v[7] * mp.cos(E) * U[1] + v[8] * mp.sin(E) * W[1]]

def least(a, b, s0, t0, hs, ht):
    """Polish the least distance near shares (s0, t0) by a shrinking grid."""
    best = None
    for _ in range(60):
        cand = []
        for i in range(-2, 3):
            for j in range(-2, 3):
                s = min(max(s0 + i * hs, 0), 1); t = min(max(t0 + j * ht, 0), 1)
                p, q = mpt(a, s), mpt(b, t)
                cand.append((mp.sqrt((p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2), s, t))
        best = min(cand, key=lambda c: c[0]); s0, t0 = best[1], best[2]; hs /= 2; ht /= 2
    return best

if __name__ == '__main__':
    prefix, cid = sys.argv[1], sys.argv[2]
    for line in open(prefix + '.meta'):
        m = json.loads(line)
        if m['id'] == cid: break
    a, b = Seg(*m['a']), Seg(*m['b']); eps = m['eps']
    print(json.dumps(m))
    s = shares(20000); P = a.pts(s); g = b.dist(P)
    E = 10 * eps
    shared = [] if m['shared'] == '-' else m['shared'].split('+')
    lo, hi = 0, len(s) - 1
    if any(w[0] == 'S' for w in shared):
        while g[lo] <= E: lo += 1
    if any(w[0] == 'E' for w in shared):
        while g[hi] <= E: hi -= 1
    k = lo + int(g[lo:hi + 1].argmin())
    t = shares(20000); Q = b.pts(t); j = int(np.hypot(*(Q - P[k]).T).argmin())
    print('float64: least past the corner %.5f eps at share %.6g of a (%.4g m from its start, %.4g from its end), share %.6g of b' % (
        g[k] / eps, s[k], np.hypot(*(P[k] - P[0])), np.hypot(*(P[k] - P[-1])), t[j]))
    hs = max(s[min(k + 1, len(s) - 1)] - s[max(k - 1, 0)], 1e-15); ht = max(t[min(j + 1, len(t) - 1)] - t[max(j - 1, 0)], 1e-15)
    d, ss, tt = least(a, b, s[k], t[j], hs, ht)
    print('mpmath: %s eps at shares %s, %s' % (mp.nstr(d / eps, 8), mp.nstr(ss, 12), mp.nstr(tt, 12)))
    for nm, sg in (('a', a), ('b', b)):
        for w, sh in (('start', 0), ('end', 1)):
            p = mpt(sg, sh); vtx = sg.a if w == 'start' else sg.b
            print(' %s %s: own end off its vertex by %s eps' % (nm, w, mp.nstr(mp.sqrt((p[0] - mp.mpf(vtx[0])) ** 2 + (p[1] - mp.mpf(vtx[1])) ** 2) / eps, 5)))
