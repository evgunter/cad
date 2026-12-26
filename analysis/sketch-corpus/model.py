"""A sketch as pieces (points P, lines L, scalars S) and relations, in two forms:

* equations with gradients at the recorded coordinates (numerical rank only);
* a relation graph for the combinatorial analysis in order.py.

A circle is a centre point plus a radius scalar.  A segment is a line plus two points on it.
"""
import math
import numpy as np


class UF:
    def __init__(s): s.p = []
    def add(s): s.p.append(len(s.p)); return len(s.p) - 1
    def f(s, i):
        while s.p[i] != i:
            s.p[i] = s.p[s.p[i]]; i = s.p[i]
        return i
    def u(s, a, b):
        a, b = s.f(a), s.f(b)
        if a == b: return False
        s.p[max(a, b)] = min(a, b); return True


class Model:
    def __init__(m):
        m.P = UF(); m.L = UF(); m.S = UF()
        m.pv = []; m.lv = []; m.sv = []
        m.kP = set(); m.kL = set(); m.kS = set()      # known (external, projected, fixed)
        m.aux = set()                                 # auxiliary lines
        m.circ = []                                   # (centre, radius scalar)
        m.rel = []                                    # (kind, args, expr, derived)
        m.tan = []
        m.red0 = 0                                    # redundant merges
        m.nmerge = 0
        m.shared = set()                              # scalars that a relation equates
        m.flags = set()

    # pieces
    def pt(m, x, y): m.pv.append((x, y)); return m.P.add()
    def ln(m, th, d, aux=False):
        m.lv.append((th, d)); i = m.L.add()
        if aux: m.aux.add(i)
        return i
    def through(m, p, q, aux=False):
        (a, b), (c, e) = m.pv[p], m.pv[q]
        th = math.atan2(e - b, c - a); return m.ln(th, m._n(th, a, b), aux)
    def at(m, p, th, aux=True): return m.ln(th, m._n(th, *m.pv[p]), aux)
    def sc(m, v): m.sv.append(v); return m.S.add()
    def seg(m, p, q):
        l = m.through(p, q); m.on(p, l); m.on(q, l); return l
    def circle(m, c, r): m.circ.append((c, m.sc(r))); return len(m.circ) - 1
    def arc(m, c, r, p, q):
        k = m.circle(c, r); m.onc(p, k); m.onc(q, k); return k
    @staticmethod
    def _n(th, x, y): return -math.sin(th) * x + math.cos(th) * y

    # relations
    def add(m, k, a, e=(), derived=False): m.rel.append((k, tuple(a), tuple(e), derived))
    def on(m, p, l): m.add('on', (p, l))
    def onc(m, p, k): m.add('onc', (p, k))
    def fixP(m, p): m.kP.add(p)
    def fixL(m, l): m.kL.add(l)
    def fixS(m, s): m.kS.add(s)
    def coincide(m, p, q):
        m.nmerge += 2
        if not m.P.u(p, q): m.red0 += 2
    def collinear(m, a, b):
        m.nmerge += 2
        if not m.L.u(a, b): m.red0 += 2
    def dist(m, p, q, e=()): m.add('pp', (p, q), e)
    def distL(m, p, l, e=()): m.add('pl', (p, l), e)
    def gap(m, a, b, e=()): m.add('gap', (a, b), e)
    def direc(m, l): m.add('dir', (l,))
    def angle(m, a, b): m.add('ang', (a, b))
    def dimS(m, s): m.add('kn', (), ((1, s),))
    def lin(m, e): m.add('lin', (), e)
    def eqS(m, a, b): m.lin(((1, a), (-1, b))); m.shared |= {a, b}
    def aligned(m, p, q, th):            # horizontal or vertical pair of points
        l = m.at(p, th); m.on(p, l); m.on(q, l); m.direc(l); return l
    def mid(m, c, a, b): m.add('mid', (c, a, b))
    def sym(m, a, b, x): m.add('sym', (a, b, x))
    def symL(m, a, b, x): m.add('symL', (a, b, x))
    def tangent(m, a, b): m.tan.append((a, b))   # each ('L',i) or ('C',i)

    def finish(m):
        """Resolve merges and tangencies, then build m.eqs and m.R."""
        P, L, S = m.P.f, m.L.f, m.S.f
        rel = []
        for k, a, e, dv in m.rel:
            if k in ('on', 'onc', 'pl'): a = (P(a[0]), a[1] if k == 'onc' else L(a[1]))
            elif k in ('pp', 'mid'): a = tuple(map(P, a))
            elif k in ('gap', 'dir', 'ang', 'symL'): a = tuple(map(L, a))
            elif k == 'sym': a = (P(a[0]), P(a[1]), L(a[2]))
            elif k in ('cpP', 'cpL'):
                f = P if k == 'cpP' else L
                a = (f(a[0]), f(a[1]), tuple(map(P, a[2])), a[3])
            rel.append((k, a, e, dv))
        m.kP = set(map(P, m.kP)); m.kL = set(map(L, m.kL)); m.kS = set(map(S, m.kS))
        m.circ = [(P(c), r) for c, r in m.circ]
        onL = {}; onC = {}
        for k, a, e, dv in rel:
            if k == 'on': onL.setdefault(a[1], set()).add(a[0])
            if k == 'onc': onC.setdefault(a[1], set()).add(a[0])
        drop = set()
        extra = []
        for (ka, a), (kb, b) in m.tan:
            if ka == 'C': ka, a, kb, b = kb, b, ka, a
            if ka == 'L':
                l = L(a); c, r = m.circ[b]
                extra.append(('pl', (c, l), ((1, r),), False))
                for p in onL.get(l, set()) & onC.get(b, set()):
                    if (p, b) in drop: continue
                    drop.add((p, b))
                    n = m.L.f(m.at(c, m.lv[l][0] + math.pi / 2))
                    extra += [('on', (c, n), (), False), ('on', (p, n), (), False), ('ang', (n, l), (), False)]
                    break
            else:
                (c, r), (d, s) = m.circ[a], m.circ[b]
                D = math.dist(m.pv[c], m.pv[d]); u, v = m.sv[r], m.sv[s]
                ex = min((abs(D - (x * u + y * v)), x, y) for x, y in ((1, 1), (1, -1), (-1, 1)))
                if c == d: m.flags.add('degenerate'); continue
                extra.append(('pp', (c, d), ((ex[1], r), (ex[2], s)), False))
                for p in onC.get(a, set()) & onC.get(b, set()):
                    q = b if (p, b) not in drop else a
                    if (p, q) in drop: continue
                    drop.add((p, q))
                    n = m.L.f(m.through(c, d, True))
                    extra += [('on', (x, n), (), False) for x in (c, d, p)]
                    break
        out = []
        for k, a, e, dv in rel:
            if k == 'onc':
                c, r = m.circ[a[1]]
                if c == a[0]: m.flags.add('degenerate'); continue
                out.append(('pp', (a[0], c), ((1, r),), dv or a in drop))
            else: out.append((k, a, e, dv))
        m.R = out + extra
        m._equations()
        return m

    def _equations(m):
        idx = {}
        def v(kind, i):
            known = {'P': m.kP, 'L': m.kL, 'S': m.kS}[kind]
            if i in known: return None
            if (kind, i) not in idx: idx[kind, i] = None
            return (kind, i)
        for i in {m.P.f(i) for i in range(len(m.pv))}: v('P', i)
        for i in {m.L.f(i) for i in range(len(m.lv))}: v('L', i)
        for i in {m.S.f(i) for i in range(len(m.sv))}: v('S', i)
        n = 0; m.var = []
        for key in sorted(idx):
            w = 1 if key[0] == 'S' else 2
            idx[key] = range(n, n + w); n += w
            m.var += [key + (j,) for j in range(w)]
        m.idx = idx; m.n = n
        # scale
        r = [abs(t) for q in m.pv for t in q] + [abs(s) for s in m.sv]
        sc = m.scale = getattr(m, 'scale', None) or max(r + [1e-9])
        first = not hasattr(m, 'target')
        if first: m.target = {}
        def tgt(i, v):                                   # a given size: the recorded one
            if first: m.target[i] = v
            return v - m.target.get(i, v)
        pv = [(x / sc, y / sc) for x, y in m.pv]; lv = [(t, d / sc) for t, d in m.lv]; sv = [s / sc for s in m.sv]
        rows = []                                        # (dict var->grad, residual, thetas used nonlinearly, tag)
        def ex(g, e, w):
            t = 0
            for c, s in e:
                t += c * sv[s]
                for q in idx.get(('S', m.S.f(s)), ()): g[q] = g.get(q, 0) + w * c
            return t
        def put(g, key, *gr):
            for q, z in zip(idx.get(key, ()), gr): g[q] = g.get(q, 0) + z
        def row(g, res, th=(), nl=False, tag=''): rows.append((g, res, tuple(th), nl, tag))
        for ri, (k, a, e, dv) in enumerate(m.R):
            if dv: continue
            g = {}
            if k in ('on', 'pl'):
                (x, y), (t, d) = pv[a[0]], lv[a[1]]; s, c = math.sin(t), math.cos(t)
                f = -s * x + c * y - d
                put(g, ('P', a[0]), -s, c); put(g, ('L', a[1]), -c * x - s * y, -1)
                if k == 'pl':
                    w = 1 if f > 0 else -1
                    val = ex(g, e, -w)
                    f = f - w * val if e else tgt(ri, f)
                row(g, f, [a[1]], tag=k)
            elif k == 'pp':
                p, q = pv[a[0]], pv[a[1]]; D = math.dist(p, q)
                if D < 1e-9 or a[0] == a[1]: m.flags.add('degenerate'); continue
                ux, uy = (p[0] - q[0]) / D, (p[1] - q[1]) / D
                put(g, ('P', a[0]), ux, uy); put(g, ('P', a[1]), -ux, -uy)
                val = ex(g, e, -1); row(g, D - val if e else tgt(ri, D), nl=True, tag=k)
            elif k == 'gap':
                (t, d), (u, h) = lv[a[0]], lv[a[1]]; w = 1 if math.cos(t - u) > 0 else -1
                f = d - w * h; z = 1 if f > 0 else -1
                put(g, ('L', a[0]), 0, 1); put(g, ('L', a[1]), 0, -w)
                val = ex(g, e, -z); row(g, f - z * val if e else tgt(ri, f), tag=k)
            elif k == 'dir': put(g, ('L', a[0]), 1, 0); row(g, tgt(ri, lv[a[0]][0]), tag=k)
            elif k == 'ang': put(g, ('L', a[0]), 1, 0); put(g, ('L', a[1]), -1, 0); row(g, tgt(ri, lv[a[0]][0] - lv[a[1]][0]), tag=k)
            elif k in ('kn', 'lin'):
                val = ex(g, e, 1); row(g, val if k == 'lin' and len(e) > 1 else tgt(ri, val), tag=k)
            elif k == 'mid':
                for j in (0, 1):
                    g = {}
                    put(g, ('P', a[0]), *((2, 0) if j == 0 else (0, 2)))
                    for z in a[1:]: put(g, ('P', z), *((-1, 0) if j == 0 else (0, -1)))
                    row(g, 2 * pv[a[0]][j] - pv[a[1]][j] - pv[a[2]][j], tag=k)
            elif k in ('sym', 'symL', 'cpP', 'cpL'):
                m._numgrad(k, a, pv, lv, put, row)
        m.rows = rows

    def _numgrad(m, k, a, pv, lv, put, row):
        """Symmetry and pattern copies: gradients by central differences."""
        L = k in ('symL', 'cpL')
        keys = [('L' if L else 'P', a[0]), ('L' if L else 'P', a[1])]
        keys += [('L', a[2])] if k in ('sym', 'symL') else [('P', p) for p in a[2]]
        x0 = [z for kk, i in keys for z in (pv if kk == 'P' else lv)[i]]
        def F(x):
            A, B = x[0:2], x[2:4]
            if k in ('sym', 'symL'):
                t, d = x[4:6]; n = (-math.sin(t), math.cos(t))
                if not L:
                    h = n[0] * A[0] + n[1] * A[1] - d
                    return [A[0] - 2 * h * n[0] - B[0], A[1] - 2 * h * n[1] - B[1]]
                th = 2 * t - A[0]
                q = (-math.sin(A[0]) * A[1], math.cos(A[0]) * A[1]); h = n[0] * q[0] + n[1] * q[1] - d
                q = (q[0] - 2 * h * n[0], q[1] - 2 * h * n[1])
            else:
                if L: th = A[0]; q = (-math.sin(th) * A[1], math.cos(th) * A[1])
                else: th = 0; q = A
                T = a[3]
                if T[0] == 'rot':
                    c, s = math.cos(T[1]), math.sin(T[1]); px, py = x[4:6]; u, v = q[0] - px, q[1] - py
                    q = (px + c * u - s * v, py + s * u + c * v); th += T[1]
                else:                                     # translation by i*(p1-p0)+j*(p3-p2)
                    q = tuple(q[z] + sum(T[1 + w] * (x[4 + 4 * w + 2 + z] - x[4 + 4 * w + z])
                                         for w in range(len(a[2]) // 2)) for z in (0, 1))
                if not L: return [q[0] - B[0], q[1] - B[1]]
            r = (th - B[0] + math.pi / 2) % math.pi - math.pi / 2
            return [r, -math.sin(B[0]) * q[0] + math.cos(B[0]) * q[1] - B[1]]
        f0 = F(x0); h = 1e-6; G = []
        for i in range(len(x0)):
            u = list(x0); w = list(x0); u[i] += h; w[i] -= h
            G.append([(p - q) / (2 * h) for p, q in zip(F(u), F(w))])
        for j in (0, 1):
            g = {}
            for z, key in enumerate(keys): put(g, key, G[2 * z][j], G[2 * z + 1][j])
            row(g, f0[j], [a[2]] if k == 'sym' else ([a[0], a[1], a[2]] if k == 'symL' else
                ([a[1]] if L else [])), tag=k)

    def moves(m, N, rng, step=1e-3):
        """Push along a random null direction and project back onto the relations by Newton.
        Returns {(kind, root): distance moved}, or None if it does not come back to them."""
        keep = list(m.pv), list(m.lv), list(m.sv)
        v = N @ rng.standard_normal(N.shape[1]); v *= step / np.abs(v).max(); x = v.copy()
        def put(x):
            for (k, i), q in m.idx.items():
                if k == 'P': m.pv[i] = tuple(keep[0][i][j] + x[q[j]] * m.scale for j in (0, 1))
                if k == 'L': m.lv[i] = (keep[1][i][0] + x[q[0]], keep[1][i][1] + x[q[1]] * m.scale)
                if k == 'S': m.sv[i] = keep[2][i] + x[q[0]] * m.scale
        ok = False
        try:
            for _ in range(60):
                put(x); m._equations(); rows = [r for r in m.rows if r[0]]
                f = np.array([r[1] for r in rows]); J = np.zeros((len(rows), m.n))
                if not len(f) or np.abs(f).max() < 1e-13: ok = True; break
                for i, r in enumerate(rows):
                    for q, z in r[0].items(): J[i, q] = z
                x = x - np.linalg.lstsq(J, f, rcond=1e-9)[0]
        finally:
            m.pv, m.lv, m.sv = keep; m._equations()
        return {k: float(max(abs(x[j]) for j in q)) for k, q in m.idx.items()} if ok else None

    def jac(m):
        rows = [r for r in m.rows if r[0]]
        J = np.zeros((len(rows), m.n))
        for i, r in enumerate(rows):
            for q, z in r[0].items(): J[i, q] = z
        nr = np.linalg.norm(J, axis=1, keepdims=True)
        return rows, J / np.where(nr > 1e-12, nr, 1)


def nullspace(J, n):
    """(rank, orthonormal null basis, gap ratio) at tolerance 1e-7 on row-normalised J."""
    if not len(J) or not n: return 0, np.eye(n), 0.
    _, s, vt = np.linalg.svd(J, full_matrices=True)
    r = int((s > 1e-7).sum())
    amb = bool(((s > 1e-9) & (s < 1e-5)).any())
    return r, vt[r:].T, amb
