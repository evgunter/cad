"""Holds each dumped wall to its definition, Σ L_k(v)·P_k(u), at 40 digits:
the arcs from centre, radius, start and sweep; L_k by solving the
interpolation on the wall's own v knots. Usage: walls.py dump.jsonl"""
import json, sys
from collections import Counter
from mpmath import mp, mpf, matrix, lu_solve, tan, atan, cos, sin, pi, ceil, floor, sqrt
mp.dps = 40
def basis(kn, p, i, x):
    # Cox–de Boor, the last span closed.
    n = len(kn) - p - 1
    k = next((j for j in range(p, n) if kn[j] <= x < kn[j+1]), None)
    if k is None: k = max(j for j in range(p, n) if kn[j] < kn[j+1])
    N = {k: mpf(1)}
    for q in range(1, p+1):
        M = {}
        for j in range(k-q, k+1):
            v = mpf(0)
            if j in N and kn[j+q] > kn[j]: v += (x-kn[j])/(kn[j+q]-kn[j])*N[j]
            if j+1 in N and kn[j+q+1] > kn[j+1]: v += (kn[j+q+1]-x)/(kn[j+q+1]-kn[j+1])*N[j+1]
            M[j] = v
        N = M
    return N
def side(s, u):
    if s[0] == 0: return (mpf(s[1])+u*(mpf(s[3])-mpf(s[1])), mpf(s[2])+u*(mpf(s[4])-mpf(s[2])))
    cx, cy, r, t0, sw = map(mpf, s[1:])
    m = max(1, int(ceil(abs(sw)/(pi/2*mpf('1.0625')))))
    k = min(m-1, max(0, int(floor(u*m)))); h = sw/m
    t = t0+(k+mpf(1)/2)*h+2*atan((2*(u*m-k)-1)*tan(h/4))
    return (cx+r*cos(t), cy+r*sin(t))
worst, stats = [], Counter()
for line in open(sys.argv[1]):
    d = json.loads(line)
    if 'err' in d:
        stats['refused'] += 1; print('REFUSED', d['seed'], d['text'], d['err']); continue
    vs = [mpf(x) for x in d['vs']]; zs = d['zs']
    for w in d['walls']:
        l, j, q, s = w['at']; ku = [mpf(x) for x in w['ku']]; kv = [mpf(x) for x in w['kv']]; pu, pv = w['pu'], w['pv']
        if w['of'] > 1: stats['cut wall'] += 1; continue
        stats['degree %d' % pu] += 1
        inner = Counter(k for k in ku if ku[0] < k < ku[-1])
        if any(m > pu-1 for m in inner.values()): print('CREASE', d['seed'], w['at'], pu, inner)
        nv = len(kv)-pv-1; nu = len(ku)-pu-1; net = w['net']
        if d['deg'] == 1 and len(zs) > 2: rows, at = [s, s+1], [mpf(0), mpf(1)]
        else: rows, at = list(range(len(zs))), vs
        A = matrix(nv, nv)
        for r, v in enumerate(at):
            for c, b in basis(kv, pv, 0, v).items(): A[r, c] = b
        off, where = mpf(0), None
        for iv in range(8):
            v = mpf(iv)/7 if iv not in (3,) else mpf('0.4142135')
            b = basis(kv, pv, 0, v); e = matrix(nv, 1)
            for c, x in b.items(): e[c] = x
            L = lu_solve(A.T, e)
            for iu in range(17):
                u = mpf(iu)/16 if iu % 5 else mpf(iu)/16*mpf('0.987')
                bu = basis(ku, pu, 0, u); num = [mpf(0)]*3; den = mpf(0)
                for a, x in bu.items():
                    for c, y in b.items():
                        P = net[a*nv+c]; f = x*y*mpf(P[3]); den += f
                        for t in range(3): num[t] += f*mpf(P[t])
                want = [mpf(0)]*3
                for r, k in enumerate(rows):
                    X = side(d['sides'][k][l][j], u)
                    for t, y in enumerate((X[0], X[1], mpf(zs[k]))): want[t] += L[r]*y
                g = sqrt(sum((num[t]/den-want[t])**2 for t in range(3)))
                if g > off: off, where = g, (float(u), float(v))
        worst.append((float(off), d['seed'], w['at'], pu, where, d['text']))
        if min(p[3] for p in net) <= 0: print('WEIGHT', d['seed'])
worst.sort(reverse=True)
print(dict(stats))
for w in worst[:12]: print(w)
for deg in sorted({w[3] for w in worst}): print('degree', deg, 'count', sum(w[3] == deg for w in worst), 'farthest', max(w[0] for w in worst if w[3] == deg))
ok = [w for w in worst if w[0] < 1e-12]; print(len(ok), 'of', len(worst), 'within 1e-12; greatest of them', ok[0][0] if ok else None)
