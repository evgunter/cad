"""Exact oracle: the flux of a trimmed spline chart by Green on level chords.
Nothing of the kernel is used. Every net is taken as exact rationals; per u span
the inner column is an exact polynomial (fmpq_poly) and the outer integral of
G/w^3 is Arb's rigorous acb.integral at 200+ bits (or exact when w is constant)."""
import struct
from fractions import Fraction
from flint import fmpq, fmpq_poly, acb, arb, ctx, arb_poly
def bits(x): return "%016x" % struct.unpack(">Q", struct.pack(">d", float(x)))[0]
def unbits(s): return struct.unpack(">d", bytes.fromhex(s))[0]
def Q(x):
    n, d = float(x).as_integer_ratio(); return fmpq(n, d)
X = fmpq_poly([0, 1])
def basis(kn, p, i):
    """The p+1 basis polynomials nonzero on the span [kn[i], kn[i+1]]: {index: poly}"""
    N = {i: fmpq_poly([1])}
    for d in range(1, p + 1):
        M = {}
        for j in range(i - d, i + 1):
            acc = fmpq_poly([0])
            if j in N:
                a, b = kn[j], kn[j + d]
                if b != a: acc += (X - a) * N[j] / (b - a)
            if j + 1 in N:
                a, b = kn[j + 1], kn[j + d + 1]
                if b != a: acc += (b - X) * N[j + 1] / (b - a)
            M[j] = acc
        N = M
    return N
def spans(kn): return [i for i in range(len(kn) - 1) if kn[i + 1] > kn[i]]
class Wall:
    """w_ij = wu_i (constant along v). pts[i][j] exact fmpq triples."""
    def __init__(s, p, q, ku, kv, pts, wu):
        s.p, s.q = p, q
        s.ku, s.kv = [Q(k) for k in ku], [Q(k) for k in kv]
        s.pts, s.wu = pts, [Q(w) for w in wu]
        s.flat = all(w == wu[0] for w in wu)
        s.U = {i: basis(s.ku, p, i) for i in spans(s.ku)}
        s.V = {i: basis(s.kv, q, i) for i in spans(s.kv)}
        s.cache = {}
    def rows(s, iu):
        """A_j(u) for all j as polynomial triples on u span iu."""
        if iu not in s.cache:
            nv = len(s.kv) - s.q - 1
            out = []
            for j in range(nv):
                v = []
                for k in range(3):
                    acc = fmpq_poly([0])
                    for i, b in s.U[iu].items(): acc += b * (s.wu[i] * s.pts[i][j][k])
                    v.append(acc)
                out.append(v)
            w = fmpq_poly([0])
            for i, b in s.U[iu].items(): w += b * s.wu[i]
            s.cache[iu] = (out, w)
        return s.cache[iu]
    def column(s, iu, top):
        """int_{v0}^{top} <A, Au x Av> dv as a polynomial in u on span iu"""
        A, w = s.rows(iu)
        G = fmpq_poly([0])
        sp = list(s.V)
        for n, iv in enumerate(sp):
            lo, hi = s.kv[iv], s.kv[iv + 1]
            last = top < hi or n == len(sp) - 1
            if last: hi = top
            if hi == lo: break
            B = s.V[iv]; js = list(B)
            # <A,Au x Av> = sum_{j,k,l} det(Aj,Ak',Al) Bj Bk Bl'
            H = {}
            for a in range(len(js)):
                for c in range(len(js)):
                    if a == c: continue
                    # det antisymmetric in (j,l): group Bj Bl' - Bl Bj'
                    if a < c:
                        H[(js[a], js[c])] = B[js[a]] * B[js[c]].derivative() - B[js[c]] * B[js[a]].derivative()
            for (j, l), h in H.items():
                x, y = A[j], A[l]
                # det(Aj,Ak',Al) = Ak' . (Al x Aj)
                cr = [y[1]*x[2]-y[2]*x[1], y[2]*x[0]-y[0]*x[2], y[0]*x[1]-y[1]*x[0]]
                for k in js:
                    I = (h * B[k]).integral(); m = I(hi) - I(lo)
                    if m == 0: continue
                    z = A[k]
                    G += (z[0].derivative()*cr[0] + z[1].derivative()*cr[1] + z[2].derivative()*cr[2]) * m
            if last: break
        return G, w
    def along(s, a, b, v):
        """int_a^b G(u, v) du, a<b: an arb"""
        a, b, v = Q(a), Q(b), Q(v)
        tot = arb(0)
        for iu in s.U:
            lo, hi = max(a, s.ku[iu]), min(b, s.ku[iu + 1])
            if hi <= lo: continue
            G, w = s.column(iu, v)
            s.deg = max(getattr(s, 'deg', 0), G.degree())
            if s.flat:
                I = G.integral(); tot += arb((I(hi) - I(lo)) / s.wu[0]**3); continue
            # panels: scale to [0,1]
            L = hi - lo; m = lo + L * X
            g, ww = G(m), w(m)
            g, ww = arb_poly(g), arb_poly(ww)
            def rule(x0, x1):
                m, h, r = arb((x0 + x1) / 2), arb((x1 - x0) / 2), arb(0)
                for x, k in GL: r += k * (lambda y: g(y) / ww(y)**3)(m + h * x)
                return (r * h).mid()
            def part(x0, x1, whole, depth):
                m = (x0 + x1) / 2
                a, b = rule(x0, m), rule(m, x1)
                scale[0] = max(scale[0], abs(float(whole)))
                # 40 nodes: halving gains some 2^-80, so the halves' sum is good
                # to far below what the two readings differ by.
                if abs(float(a + b - whole)) <= 1e-24 * scale[0]: return a + b
                assert depth < 60, "no value"
                return part(x0, m, a, depth + 1) + part(m, x1, b, depth + 1)
            scale = [0.0]
            tot += arb(part(fmpq(0), fmpq(1), rule(fmpq(0), fmpq(1)), 0), 1e-22 * scale[0]) * arb(L)
        return tot
    def flux(s, loops):
        """-oint G du over level and vertical chords"""
        t = arb(0)
        for l in loops:
            for au, av, bu, bv in l:
                if au == bu or av == s.kv[0] == bv: continue
                assert av == bv
                x = s.along(min(au, bu), max(au, bu), av)
                t += -x if bu > au else x
        return t
def line(id, w, ku, kv, pts, wu, loops, width=0.0, first=0, last=0, budget=0, wv=None):
    o = [str(id), str(first), str(last), str(budget), str(w[0]), str(w[1])]
    f = [float(len(ku)), *ku, float(len(kv)), *kv, width]
    for i, r in enumerate(pts):
        for j, p in enumerate(r): f += [*p, wu[i] * (wv[j] if wv else 1.0)]
    f.append(float(len(loops)))
    for l in loops:
        f.append(float(len(l)))
        for c in l: f += list(c)
    return " ".join(o + [bits(x) for x in f])
ctx.prec = 260
GL = [arb.legendre_p_root(40, k, weight=True) for k in range(40)]
