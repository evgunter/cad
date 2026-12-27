"""Each NET's flux by Gauss's rule at 300 bits off its stored numbers, against
the READ and RUN lines: a miss, its size over the width, and the width over the
flux's own terms. Usage: lane_oracle.py file"""
import sys, struct
from flint import arb, arb_mat, ctx
ctx.prec = 300
def fl(s): return [arb(struct.unpack('>d', bytes.fromhex(x.zfill(16)))[0]) for x in s.split(',')]
R = {}
def rule(n):
    if n not in R: R[n] = [arb.legendre_p_root(n, k, weight=True) for k in range(n)]
    return R[n]
def basis(U, p, s, t):
    N = [arb(1)]; L = [None]; H = [None]
    for j in range(1, p + 1):
        L.append(t - U[s + 1 - j]); H.append(U[s + j] - t); c = arb(0); M = []
        for r in range(j):
            x = N[r] / (H[r + 1] + L[j - r]); M.append(c + H[r + 1] * x); c = L[j - r] * x
        N = M + [c]
    return N
def rows(U, p, n, spans, nodes, cut):
    """Basis and derivative values at the nodes, as matrices, with weights."""
    B, D, W = [], [], []
    for s, a, b in spans:
        for k in range(cut):
            lo, hi = a + (b - a) * k / cut, a + (b - a) * (k + 1) / cut
            for x, w in rule(nodes):
                t = lo + (hi - lo) * (x + 1) / 2
                v = basis(U, p, s, t); d = basis(U, p - 1, s, t)
                rb, rd = [arb(0)] * n, [arb(0)] * n
                for i, y in enumerate(v): rb[s - p + i] = y
                for i, y in enumerate(d):   # N_{s-p+1+i, p-1}
                    j = s - p + 1 + i; g = arb(p) * y / (U[j + p] - U[j])
                    rd[j] = rd[j] + g; rd[j - 1] = rd[j - 1] - g
                B.append(rb); D.append(rd); W.append(w * (hi - lo) / 2)
    return arb_mat(B), arb_mat(D), W
def spans(U, p, n, a, b):
    out = []
    for s in range(p, n):
        lo, hi = U[s], U[s + 1]
        lo, hi = (a if a > lo else lo), (b if b < hi else hi)
        if hi > lo: out.append((s, lo, hi))
    return out
def adaptive(l, tol):
    """The flux by pieces of each u span, each halved until it and its halves
    agree to its share of `tol`; the summed disagreement beside it."""
    p, q, nu, nv = map(int, l[3:7]); U, V, P, w, r = map(fl, l[7:12])
    ev = 1 if int(l[2]) not in (7, 9) else 4
    Bv, Dv, Wv = rows(V, q, nv, spans(V, q, nv, r[2], r[3]), 2 * q + 2 if ev == 1 else 40, ev)
    net = [arb_mat([[P[3 * (i * nv + j) + c] * w[i * nv + j] for j in range(nv)] for i in range(nu)]) for c in range(3)]
    net.append(arb_mat([[w[i * nv + j] for j in range(nv)] for i in range(nu)]))
    N0 = [m * Bv.transpose() for m in net]; N1 = [m * Dv.transpose() for m in net[:3]]
    def piece(s, lo, hi):
        Bu, Du, Wu = rows(U, p, nu, [(s, lo, hi)], 40, 1)
        A = [Bu * m for m in N0]; Au = [Du * m for m in N0[:3]]; Av = [Bu * m for m in N1]; tot = arb(0)
        for i, wu in enumerate(Wu):
            for j, wv in enumerate(Wv):
                a, b, c = ([m[i, j] for m in X[:3]] for X in (A, Au, Av))
                tot += wu * wv * sum(a[k] * (b[(k+1)%3] * c[(k+2)%3] - b[(k+2)%3] * c[(k+1)%3]) for k in range(3)) / A[3][i, j] ** 3
        return tot
    total, err = arb(0), 0.0
    open_ = [(s, lo, hi, piece(s, lo, hi), 0) for s, lo, hi in spans(U, p, nu, r[0], r[1])]
    while open_:
        s, lo, hi, was, depth = open_.pop(); m = (lo + hi) / 2; m = arb(float(m.mid()))
        a, b = piece(s, lo, m), piece(s, m, hi); e = abs(float((a + b - was).mid()))
        if e < tol or depth > 60: total += a + b; err += e
        else: open_ += [(s, lo, m, a, depth + 1), (s, m, hi, b, depth + 1)]
    return total, err + float(total.rad())
nets, out, bad = {}, {}, 0
for line in open(sys.argv[1]):
    l = line.split()
    if l[0] == 'NET': nets[l[1]] = l
    elif l[0] in ('READ', 'RUN') and l[3] != 'ERR':
        if l[1] not in out:
            n = nets[l[1]]
            out[l[1]] = adaptive(n, 1e-4 * (float(l[4]) - float(l[3])))
        t, err = out[l[1]]; lo, hi = arb(float(l[3])), arb(float(l[4]))
        # READ widens by nothing: the enclosure must hold the truth.
        miss = max(float((lo - t).mid()), float((t - hi).mid())); wd = float(l[4]) - float(l[3])
        flag = '  <-- MISS' if miss > err else '  <-- UNSURE' if miss > -err else ''
        bad += bool(flag)
        print(l[0], l[1], 'kind', l[2], 'flux %.6e' % float(t.mid()), 'width %.2e' % wd, 'rel %.1e' % (wd / (abs(float(t.mid())) + 1e-300)), 'inside %.2f' % (-2 * miss / wd if wd else -miss), 'oracle %.0e' % err, 'floor', *l[8:10] if l[0] == 'READ' else l[7:9], flag)
print('misses', bad, 'of', len(out))
