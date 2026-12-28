"""Each CASE's flux off its stored numbers, against every round of its RUN.
The region under a cut is, by Green, minus the cut's own integral of
G(u, v) = int_0^v f(u, s) ds, which the lane integrates too; nothing else is
shared. The cut's exact polynomial spans are split where they cross the chart's
knot lines (fmpq_poly.complex_roots, certified), and each stretch is read by
Gauss's rule of 60 points at 200 bits, halved until the halves agree.
arc_oracle.py file [mod rem]"""
import sys, struct
from flint import arb, acb, arb_poly, fmpq, fmpq_poly, ctx
ctx.prec = 200
unbit = lambda s: [struct.unpack('>d', bytes.fromhex(x.zfill(16)))[0] for x in s.split(',')]
def Q(x): n, d = float(x).as_integer_ratio(); return fmpq(n, d)
R = {}
def rule(n):
    if n not in R: R[n] = [arb.legendre_p_root(n, k, weight=True) for k in range(n)]
    return R[n]
def bern(p, U, s, C):
    """The span [U[s], U[s+1]] as a polynomial of the parameter, by de Boor's own recursion."""
    X = fmpq_poly([0, 1]); d = [fmpq_poly([c]) for c in C[s - p:s + 1]]
    for r in range(1, p + 1):
        for j in range(p, r - 1, -1):
            lo, hi = U[s - p + j], U[s + 1 + j - r]
            a = (X - fmpq_poly([lo])) * (1 / (hi - lo)); d[j] = d[j - 1] + (d[j] - d[j - 1]) * a
    return d[p]
def funs(p, U, s, t):
    """The p+1 basis values and slopes on span s at t."""
    def b(p):
        N = [arb(1)]
        for j in range(1, p + 1):
            M, c = [], arb(0)
            for r in range(j):
                R_, L = U[s + r + 1] - t, t - U[s + 1 - j + r]; x = N[r] / (R_ + L)
                M.append(c + R_ * x); c = L * x
            N = M + [c]
        return N
    v = b(p); w = b(p - 1); D = [arb(0)] * (p + 1)
    for i, x in enumerate(w):
        g = arb(p) * x / (U[s - p + 1 + i + p] - U[s - p + 1 + i]); D[i + 1] += g; D[i] -= g
    return v, D
def value(l):
    p, q = int(l[3]), int(l[4]); fu, fv = unbit(l[5]), unbit(l[6]); P, W = unbit(l[7]), unbit(l[8])
    deg = int(l[9]); kc = [Q(x) for x in unbit(l[10])]; c = unbit(l[11]); fw = l[12] == 'true'
    U, V = [arb(x) for x in fu], [arb(x) for x in fv]; nv = len(V) - q - 1
    net = [[[arb(W[i * nv + j]) * arb(P[3 * (i * nv + j) + k]) for k in range(3)] + [arb(W[i * nv + j])] for j in range(nv)] for i in range(len(U) - p - 1)]
    su = [i for i in range(p, len(fu) - p - 1) if fu[i + 1] > fu[i]]; sv = [i for i in range(q, len(fv) - q - 1) if fv[i + 1] > fv[i]]
    pre = {}
    m = (3 * q + 1) // 2 + 1
    both = any(W[i * nv + j] != W[i * nv] for i in range(len(net)) for j in range(nv))
    if both: m = 40
    def nodes(j, top=None):
        lo, hi = V[j], V[j + 1] if top is None else top; h = (hi - lo) / 2
        return [(k * h, funs(q, V, j, lo + h * (1 + x))) for x, k in rule(m)]
    def G(u, v, i, j):
        B, D = funs(p, U, i, u)
        A = [[sum((B[a] * net[i - p + a][n][k] for a in range(p + 1)), arb(0)) for k in range(4)] for n in range(nv)]
        E = [[sum((D[a] * net[i - p + a][n][k] for a in range(p + 1)), arb(0)) for k in range(3)] for n in range(nv)]
        tot = arb(0)
        for s in sv:
            if s > j: break
            if s < j and s not in pre: pre[s] = nodes(s)
            for w, (b, d) in (pre[s] if s < j else nodes(j, v)):
                S = [sum((b[n] * A[s - q + n][k] for n in range(q + 1)), arb(0)) for k in range(4)]
                T = [sum((b[n] * E[s - q + n][k] for n in range(q + 1)), arb(0)) for k in range(3)]
                Z = [sum((d[n] * A[s - q + n][k] for n in range(q + 1)), arb(0)) for k in range(3)]
                tot += w * sum(S[k] * (T[(k+1)%3] * Z[(k+2)%3] - T[(k+2)%3] * Z[(k+1)%3]) for k in range(3)) / S[3] ** 3
        return tot
    total, err = arb(0), 0.0
    cu, cv = [Q(x) for x in c[0::2]], [Q(x) for x in c[1::2]]
    for s in range(deg, len(kc) - deg - 1):
        if kc[s + 1] == kc[s]: continue
        pu, pv = bern(deg, kc, s, cu), bern(deg, kc, s, cv); du = pu.derivative()
        if du == 0: continue
        qu, qv = pu, pv; pu, pv, du = arb_poly(pu), arb_poly(pv), arb_poly(du)
        lo, hi = arb(kc[s]), arb(kc[s + 1]); cut = [lo, hi]
        for f, K in ((qu, fu), (qv, fv)):
            for x in sorted(set(K)):
                g = f - fmpq_poly([Q(x)])
                if g.degree() < 1: continue
                for z, _ in g.complex_roots():
                    if z.imag.contains(0) and z.real > lo and z.real < hi: cut.append(z.real.mid())
        cut.sort(key=lambda x: (float(x), ))
        cut.sort(key=__import__('functools').cmp_to_key(lambda a, b: -1 if a < b else 1 if b < a else 0))
        def piece(a, b):
            h, mid = (b - a) / 2, (a + b) / 2
            um, vm = float(pu(mid).mid()), float(pv(mid).mid())
            i = max((x for x in su if fu[x] <= um), default=su[0]); j = max((x for x in sv if fv[x] <= vm), default=sv[0])
            return h * sum((w * G(pu(t).mid(), pv(t).mid(), i, j) * du(t) for x, w in rule(60) for t in [mid + h * x]), arb(0))
        todo = [(a, b, piece(a, b), 0) for a, b in zip(cut, cut[1:])]
        while todo:
            a, b, was, dep = todo.pop(); mid = ((a + b) / 2).mid(); x, y = piece(a, mid), piece(mid, b); e = abs(float((x + y - was).mid()))
            if e < 1e-17 or dep > 40: total += x + y; err += e
            else: todo += [(a, mid, x, dep + 1), (mid, b, y, dep + 1)]
    t = -total if fw else total
    return t, err + float(t.rad())
if __name__ == '__main__':
    cases, done, bad, un = {}, {}, 0, 0; m, r = (int(sys.argv[2]), int(sys.argv[3])) if len(sys.argv) > 2 else (1, 0)
    for line in open(sys.argv[1]):
        l = line.split()
        if l[0] == 'CASE': cases[l[1]] = l
        elif l[0] == 'RUN' and int(l[1]) % m == r:
            t, e = value(cases[l[1]]); out = []
            for x in line.split('|')[1].split():
                lo, hi, _ = x.split(':'); lo, hi = float(lo), float(hi)
                miss = max(float((arb(lo) - t).mid()), float((t - arb(hi)).mid()))
                out.append((miss, hi - lo)); bad += miss > e; un += -e < miss <= e
            print(' '.join(l[:7]), 'truth %.12e' % float(t.mid()), 'oracle %.0e' % e, 'widths', ' '.join('%.1e' % w for _, w in out), 'worst inside %.2f' % (min(-2 * a / b if b else -a for a, b in out) if out else 9), '<-- MISS %s' % [(k, '%.1e' % a, '%.1e' % b) for k, (a, b) in enumerate(out) if a > e][:3] if any(a > e for a, _ in out) else '', flush=True)
    print('misses', bad, 'unsure', un, 'cases', len(cases))
