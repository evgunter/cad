"""Combinatorial ordering of a sketch: pin one piece at a time (a), and merge rigid clusters (b).

Coordinates are used here only (1) to ask whether two directions are parallel or two
points coincide, (2) for a 3x3 independence test of the three-relation circle step and
(3) for the FREE set, which comes from the numerical null space in model.py.
"""
import math
import numpy as np
from model import UF, nullspace
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import maximum_bipartite_matching, connected_components

EPS = 1e-6


def gapof(a, b): return a[1] - b[1] * (1 if math.cos(a[0] - b[0]) > 0 else -1)


def par(a, b): return abs(math.sin(a - b)) < EPS


class Cl:
    __slots__ = ('P', 'L', 'D')
    def __init__(s, P=(), L=(), D=()): s.P = set(P); s.L = set(L); s.D = set(D)
    def size(s): return len(s.P) + len(s.L)
    def els(s): return s.P | {~l for l in s.L}


class Order:
    def __init__(o, m, clusters, carry=None, halve=True):
        """carry: None, 'shared' (values equated by a relation) or 'any' (every radius too)."""
        o.m = m; o.clusters = clusters; o.carry = carry; o.halve = halve; o.guess = []; o.steps = []
        o.S = UF(); [o.S.add() for _ in m.sv]
        for i in range(len(m.sv)): o.S.u(i, m.S.f(i))
        o.L = UF(); [o.L.add() for _ in m.lv]
        for i in range(len(m.lv)): o.L.u(i, m.L.f(i))
        o.known = set(m.kS); R = []
        shared = set(m.shared)
        sv = [s / m.scale for s in m.sv]
        o.pv = [(x / m.scale, y / m.scale) for x, y in m.pv]
        # equal values
        for k, a, e, dv in m.R:
            if k == 'lin' and len(e) == 2 and e[0][0] == -e[1][0]: o.S.u(e[0][1], e[1][1])
        # known pieces in one place are one piece (several references to one axis or vertex)
        kl = sorted(m.kL)
        for i in range(len(kl)):
            for j in range(i):
                x, y = [(m.lv[l][0], m.lv[l][1] / m.scale) for l in (kl[i], kl[j])]
                if par(x[0], y[0]) and abs(gapof(x, y)) < 1e-9: o.L.u(kl[i], kl[j]); break
        # lines that share two separate points are one line
        ch = True
        while ch:
            ch = False; by = {}
            for k, a, e, dv in m.R:
                if k == 'on': by.setdefault(a[0], set()).add(o.L.f(a[1]))
            seen = {}
            for p, ls in by.items():
                ls = sorted(ls)
                for i in range(len(ls)):
                    for j in range(i):
                        q = seen.setdefault((ls[j], ls[i]), p)
                        if math.dist(o.pv[p], o.pv[q]) > EPS and par(m.lv[ls[i]][0], m.lv[ls[j]][0]):
                            ch |= o.L.u(ls[i], ls[j])
        for k, a, e, dv in m.R:
            if k in ('on', 'pl'): a = (a[0], o.L.f(a[1]))
            elif k in ('gap', 'dir', 'ang', 'symL', 'cpL'):
                a = tuple(map(o.L.f, a[:2])) + (tuple(a[2:]) if k == 'cpL' else tuple(map(o.L.f, a[2:])))
            elif k == 'sym': a = a[:2] + (o.L.f(a[2]),)
            e = tuple((c, o.S.f(s)) for c, s in e)
            if k in ('gap',) and a[0] == a[1]: continue
            R.append((k, a, e))
        o.lv = [(t, d / m.scale) for t, d in m.lv]
        onp = {}
        for k, a, e in R:
            if k == 'on': onp.setdefault(a[1], set()).add(a[0])
        # derived relations of the ternary ones: an unknown half length
        def hs(v):
            o.S.add(); sv.append(v); s = len(o.S.p) - 1; shared.add(s); return ((1, s),)
        for k, a, e in list(R):
            if k == 'mid':
                h = hs(math.dist(o.pv[a[1]], o.pv[a[2]]) / 2)
                R += [('pp', (a[0], a[1]), h), ('pp', (a[0], a[2]), h)]
                R += [('on', (a[0], l), ()) for l, s in onp.items() if a[1] in s and a[2] in s and a[0] not in s]
            if k == 'sym':
                h = hs(abs(o.lv[a[2]][1] - m._n(o.lv[a[2]][0], *o.pv[a[0]])))
                R += [('pl', (a[0], a[2]), h), ('pl', (a[1], a[2]), h)]
                R += [('ang', (l, a[2]), ()) for l, s in onp.items() if a[0] in s and a[1] in s and math.dist(o.pv[a[0]], o.pv[a[1]]) > EPS]
            if k in ('cpP', 'cpL') and a[3][0] == 'rot':       # a rotated copy is as far from the pivot
                c = a[2][0]; q = o.pv[c]
                if k == 'cpP' and a[0] != a[1] and c not in a[:2]:
                    h = hs(math.dist(o.pv[a[0]], q)); R += [('pp', (c, a[0]), h), ('pp', (c, a[1]), h)]
                if k == 'cpL' and a[0] != a[1]:
                    h = hs(abs(m._n(o.lv[a[0]][0], *q) - o.lv[a[0]][1]))
                    R += [('pl', (c, a[0]), h), ('pl', (c, a[1]), h)]
        o.R = R; o.sv = sv
        o.D = UF(); [o.D.add() for _ in m.lv]; o.d0 = o.D.add()
        for k, a, e in R:
            if k == 'dir': o.D.u(a[0], o.d0)
            if k in ('ang', 'gap', 'cpL'): o.D.u(a[0], a[1])
            if k == 'kn': o.known.add(e[0][1])
        for l in m.kL: o.D.u(o.L.f(l), o.d0)
        # a midpoint is equally far from two parallel lines through the ends; mirrored
        # lines parallel to the mirror are equally far from it (a value carried, not known)
        o.guard = {}                                   # scalar: lines that must be known parallel first
        for k, a, e in list(R):
            if k == 'mid':
                for x in {o.L.f(l) for l, s in onp.items() if a[1] in s and a[2] not in s}:
                    for y in {o.L.f(l) for l, s in onp.items() if a[2] in s and a[1] not in s}:
                        if par(o.lv[x][0], o.lv[y][0]):
                            h = hs(abs(m._n(o.lv[x][0], *o.pv[a[0]]) - o.lv[x][1])); o.guard[h[0][1]] = (x, y)
                            R += [('pl', (a[0], x), h), ('pl', (a[0], y), h)]
            if k == 'sym' and math.dist(o.pv[a[0]], o.pv[a[1]]) > EPS:
                for x in {o.L.f(l) for l, s in onp.items() if a[0] in s} - {a[2]}:
                    for y in {o.L.f(l) for l, s in onp.items() if a[1] in s} - {a[2], x}:
                        if par(o.lv[x][0], o.lv[a[2]][0]) and par(o.lv[y][0], o.lv[a[2]][0]):
                            h = hs(abs(gapof(o.lv[x], o.lv[a[2]]))); o.guard[h[0][1]] = (x, y, a[2])
                            R += [('gap', (x, a[2]), h), ('gap', (y, a[2]), h)]
            if k == 'symL' and par(o.lv[a[0]][0], o.lv[a[2]][0]) and a[2] not in a[:2]:
                h = hs(abs(gapof(o.lv[a[0]], o.lv[a[2]]))); o.guard[h[0][1]] = a
                R += [('gap', (a[0], a[2]), h), ('gap', (a[1], a[2]), h)]
        o.symdirs()
        # one distance named twice is one value
        same = {}
        for k, a, e in R:
            if k in ('pp', 'pl', 'gap') and (not e or len(e) == 1 and e[0][0] == 1):
                g = (k,) + (tuple(sorted(a)) if k != 'pl' else a); w = same.setdefault(g, e)
                if w == e: continue
                if not w or not e: o.known.add((w or e)[0][1]); same[g] = ()
                else: o.S.u(w[0][1], e[0][1])
        o.half = []                                   # (scalar, relation whose value is twice it)
        val = {}
        for k, a, e in R:
            if k == 'pl' and len(e) == 1: val.setdefault((k, a[0], o.S.f(e[0][1])), set()).add(a[1])
            if k == 'mid': o.half += [(e2[0][1], 'P', a[1], a[2], ()) for k2, a2, e2 in R
                                      if k2 == 'pp' and a2 == (a[0], a[1]) and len(e2) == 1]
            if k == 'gap' and len(e) == 1:
                for x, y in (a, a[::-1]): val.setdefault((k, y, o.S.f(e[0][1])), set()).add(x)
        for (k, p, o_s), xs in val.items():
            xs = sorted(xs)
            if k == 'gap':                                 # x and y equally far from the line p, either side
                for i in range(len(xs)):
                    for j in range(i):
                        w = 1 if math.cos(o.lv[xs[i]][0] - o.lv[xs[j]][0]) > 0 else -1
                        if gapof(o.lv[xs[i]], o.lv[p]) * gapof(o.lv[xs[j]], o.lv[p]) * w < 0:
                            o.half.append((o_s, 'L', xs[i], xs[j], (p,)))
            if k == 'pl':
                for i in range(len(xs)):
                    for j in range(i):
                        x, y = xs[i], xs[j]
                        w = 1 if math.cos(o.lv[x][0] - o.lv[y][0]) > 0 else -1
                        if par(o.lv[x][0], o.lv[y][0]) and \
                                w * (m._n(o.lv[x][0], *o.pv[p]) - o.lv[x][1]) * (m._n(o.lv[y][0], *o.pv[p]) - o.lv[y][1]) < 0:
                            o.half.append((o_s, 'L', x, y, ()))
        o.gapk = {('L' if k == 'gap' else 'P',) + tuple(sorted(a)): e for k, a, e in R if k in ('gap', 'pp')}
        o.shared = {o.S.f(s) for s in shared}
        o.lins = [e for k, a, e in R if k in ('kn', 'lin') and len(e) != 2 or (k == 'lin' and len(e) == 2)]
        o.known = {o.S.f(s) for s in o.known}
        o.adjP = {}; o.adjL = {}; o.adjD = {}
        for r in R:
            k, a, e = r
            if k in ('on', 'pl'): o._a(o.adjP, a[0], r); o._a(o.adjL, a[1], r)
            elif k == 'pp': o._a(o.adjP, a[0], r); o._a(o.adjP, a[1], r)
            elif k == 'gap': o._a(o.adjL, a[0], r); o._a(o.adjL, a[1], r)
            elif k == 'mid': [o._a(o.adjP, p, r) for p in set(a)]
            elif k == 'sym': o._a(o.adjP, a[0], r); o._a(o.adjP, a[1], r); o._a(o.adjL, a[2], r)
            elif k == 'symL': [o._a(o.adjL, l, r) for l in set(a)]
            elif k == 'cpP': [o._a(o.adjP, p, r) for p in set(a[:2]) | (set(a[2]) if a[3][0] == 'rot' else set())]
            elif k == 'cpL': [o._a(o.adjL, l, r) for l in set(a[:2])]
        o.allP = {m.P.f(i) for i in range(len(m.pv))}
        o.allL = {o.L.f(i) for i in range(len(m.lv))}
        o.rad = {}
        for c, r in m.circ: o.rad.setdefault(c, []).append(o.S.f(r))
        o.scal()
        o.G = Cl(m.kP, {o.L.f(l) for l in m.kL}, {o.d0})
        o.C = [o.G]
        o.free = None

    @staticmethod
    def _a(d, k, r): d.setdefault(k, []).append(r)

    def unk(o, e):
        u = {}
        for c, s in e:
            s, w = o.S.f(s), s
            if w in o.guard and len({o.D.f(x) for x in o.guard[w]}) > 1: return {'not parallel yet': 1}
            if s not in o.known: u[s] = u.get(s, 0) + c
        return {s: c for s, c in u.items() if c}

    def symdirs(o):
        """Two of a mirrored pair and its mirror at a known angle: the third is too."""
        any_ = False; ch = True
        while ch:
            ch = False
            for k, a, e in o.R:
                if k == 'symL' and len({o.D.f(x) for x in a}) == 2:
                    for x in a[1:]: ch |= o.D.u(a[0], x)
            any_ |= ch
        return any_

    def level(o, k, *ls):
        """Whether the lines that a halving needs parallel are known to be so by now."""
        return k == 'P' or len({o.D.f(x) for x in ls}) == 1

    def know(o, s):
        if s in o.known: return False
        o.known.add(s); o.scal(); return True

    def scal(o):
        ch = True
        while ch:
            ch = False
            for e in o.lins:
                u = o.unk([(c, o.S.f(s)) for c, s in e])
                if len(u) == 1: o.known.add(next(iter(u))); ch = True
            if o.halve:
                for s, k, x, y, z in o.half:
                    e = o.gapk.get((k,) + tuple(sorted((x, y))))
                    if o.S.f(s) not in o.known and e is not None and not o.unk(e) and o.level(k, x, y, *z):
                        o.known.add(o.S.f(s)); ch = True

    def dirknown(o, l, K): return o.D.f(l) in {o.D.f(x) for x in K.D | K.L}

    def oneline(o, a, b):
        """The same carrier: a line square to a mirror is its own image and does not place it."""
        (t, d), (u, h) = o.lv[a], o.lv[b]
        return par(t, u) and abs(d - h * (1 if math.cos(t - u) > 0 else -1)) < EPS

    # -- loci: where may e lie, given the cluster K
    def lociP(o, p, K, extra=()):
        """[(kind, angle or centre, root kind, relation)], or 'ALL' when a ternary relation pins it."""
        out = []
        for r in o.adjP.get(p, ()):
            k, a, e = r
            if k == 'on' and a[1] in K.L: out.append(('l', a[1], 'on', r))
            elif k == 'pl' and a[1] in K.L and not o.unk(e): out.append(('l', a[1], 'side', r))
            elif k == 'pp':
                q = a[0] if a[1] == p else a[1]
                if q in K.P and q != p and not o.unk(e): out.append(('c', q, 'circle', r))
            elif k == 'mid' and all(q in K.P for q in a if q != p): return 'ALL'
            elif k == 'sym' and a[2] in K.L and (a[0] in K.P or a[1] in K.P): return 'ALL'
            elif k == 'cpP' and p in a[2] and a[0] in K.P and a[1] in K.P and math.dist(o.pv[a[0]], o.pv[a[1]]) > EPS: return 'ALL'
            elif k == 'cpP' and p in a[:2] and set(a[2]) <= K.P and (a[0] in K.P or a[1] in K.P): return 'ALL'
        for C in extra:
            if p in C.P:
                out += [('c', q, 'cluster', None) for q in C.P & K.P]
                out += [('l', l, 'cluster', None) for l in C.L & K.L]
        return out

    def pairP(o, loc):
        """A pair of independent loci with the fewest roots, or None."""
        if loc == 'ALL': return ()
        rank = {'on': 0, 'side': 1, 'cluster': 2, 'circle': 2}
        loc = sorted(loc, key=lambda t: rank[t[2]])
        for i in range(len(loc)):
            for j in range(i):
                a, b = loc[j], loc[i]
                if a[0] == b[0] == 'l':
                    if not par(o.lv[a[1]][0], o.lv[b[1]][0]): return a, b
                elif a[0] == b[0] == 'c':
                    if math.dist(o.pv[a[1]], o.pv[b[1]]) > EPS: return a, b
                else: return a, b
        return None

    def lociL(o, l, K, extra=()):
        out = []
        mine = [a[0] for k, a, e in o.adjL.get(l, ()) if k == 'on']
        for x in K.L:                              # both ends on a line already placed: that line
            on = [p for p in mine if p in K.P and abs(o.m._n(o.lv[x][0], *o.pv[p]) - o.lv[x][1]) < 1e-9 or
                  any(k == 'on' and a[1] == x for k, a, e in o.adjP.get(p, ()))]
            if any(math.dist(o.pv[p], o.pv[on[0]]) > EPS for p in on[1:]): return 'ALL'
        for r in o.adjL.get(l, ()):
            k, a, e = r
            if k == 'on' and a[0] in K.P: out.append((a[0], 'on', r))
            elif k == 'pl' and a[0] in K.P and not o.unk(e): out.append((a[0], 'side', r))
            elif k == 'gap':
                x = a[0] if a[1] == l else a[1]
                if x in K.L and not o.unk(e): out.append((~x, 'gap', r))
            elif k == 'sym' and a[0] in K.P and a[1] in K.P and math.dist(o.pv[a[0]], o.pv[a[1]]) > EPS: return 'ALL'
            elif k == 'symL' and sum(x in K.L for x in set(a)) == 2 and (l != a[2] or not o.oneline(*a[:2])): return 'ALL'
            elif k == 'cpL' and set(a[2]) <= K.P and (a[0] in K.L or a[1] in K.L): return 'ALL'
        for C in extra:
            if l in C.L:
                out += [(q, 'cluster', None) for q in C.P & K.P]
                out += [(~x, 'cluster', None) for x in C.L & K.L if par(o.lv[x][0], o.lv[l][0])]
        return out

    def pairL(o, l, loc, K):
        if loc == 'ALL': return ()
        if o.dirknown(l, K):
            loc = sorted(loc, key=lambda t: t[1] != 'on')
            return (loc[0],) if loc else None
        loc = [t for t in loc if t[0] >= 0]
        loc.sort(key=lambda t: t[1] != 'on')
        for i in range(len(loc)):
            for j in range(i):
                if math.dist(o.pv[loc[i][0]], o.pv[loc[j][0]]) > EPS: return loc[j], loc[i]
        return None

    def kinds(o, p, w):
        """The loci's kinds; a circle centred on the other locus, a line, is a length 'along' it."""
        k = [t[2] for t in w]
        if len(w) == 2 and {w[0][0], w[1][0]} == {'l', 'c'}:
            l, c = (w[0], w[1]) if w[0][0] == 'l' else (w[1], w[0])
            if l[2] == 'on' and abs(o.m._n(o.lv[l[1]][0], *o.pv[c[1]]) - o.lv[l[1]][1]) < EPS: k = ['on', 'along']
        return tuple(k)

    def circle_step(o, p, K):
        """Centre p with one unknown own radius: three relations fix both (Apollonius)."""
        for s in set(o.rad.get(p, ())):
            if s in o.known: continue
            rows = []; n = 0
            for k, a, e in o.adjP.get(p, ()):
                u = o.unk(e)
                if u and set(u) != {s}: continue
                c = u.get(s, 0)
                if k in ('on', 'pl') and a[1] in K.L:
                    t, d = o.lv[a[1]]; f = o.m._n(t, *o.pv[p]) - d
                    rows.append((-math.sin(t), math.cos(t), -c if f > 0 else c))
                elif k == 'pp':
                    q = a[0] if a[1] == p else a[1]
                    D = math.dist(o.pv[p], o.pv[q])
                    if q in K.P and D > EPS:
                        rows.append(((o.pv[p][0] - o.pv[q][0]) / D, (o.pv[p][1] - o.pv[q][1]) / D, -c))
            if len(rows) >= 3 and np.linalg.svd(np.array(rows), compute_uv=False)[2] > 1e-6: return s
        return None

    def learn(o, K):
        """Scalars measurable in K, and directions shared by its lines."""
        ch = False
        for k, a, e in o.R:
            if not e: continue
            if k == 'pp' and a[0] in K.P and a[1] in K.P or k == 'pl' and a[0] in K.P and a[1] in K.L \
                    or k == 'gap' and a[0] in K.L and a[1] in K.L:
                u = o.unk(e)
                if len(u) == 1 and 'not parallel yet' not in u: ch |= o.know(next(iter(u)))
        if o.halve:
            for s, k, x, y, z in o.half:
                if x in (K.L if k == 'L' else K.P) and y in (K.L if k == 'L' else K.P) and o.level(k, x, y, *z): ch |= o.know(o.S.f(s))
        x = list(K.L) + list(K.D); d = False
        for y in x[1:]: d |= o.D.u(x[0], y)
        if d: ch = True; o.symdirs()
        return ch

    def grow(o, K, log=None):
        """Pin pieces to K one at a time until nothing more can be pinned."""
        any_ = False
        while True:
            ch = o.learn(K)
            extra = [C for C in o.C if C is not K] if o.clusters else ()
            cl = o.near(K, extra)
            for final in (False, True):              # one-root steps first
                for l in sorted(x for t, x in cl if t == 'L'):
                    if l in K.L: continue
                    w = o.pairL(l, o.lociL(l, K, extra), K)
                    if w is None or (not final and any(t[1] != 'on' for t in w)): continue
                    K.L.add(l); ch = True
                    if log is not None:
                        log.append(('L', l, tuple(t[1] for t in w), o.dirknown(l, K) and len(w) == 1))
                for p in sorted(x for t, x in cl if t == 'P'):
                    if p in K.P: continue
                    w = o.pairP(o.lociP(p, K, extra))
                    if w is None:
                        if not final: continue
                        s = o.circle_step(p, K)
                        if s is None: continue
                        o.know(s); K.P.add(p); ch = True
                        if log is not None: log.append(('A', p, (), False))
                        continue
                    if not final and any(t[2] != 'on' for t in w): continue
                    K.P.add(p); ch = True
                    if log is not None: log.append(('P', p, o.kinds(p, w), False))
                if ch: break
            if not ch: return any_
            any_ = True

    def near(o, K, extra):
        s = set()
        for p in K.P:
            for k, a, e in o.adjP.get(p, ()): s |= o.other(k, a)
        for l in K.L:
            for k, a, e in o.adjL.get(l, ()): s |= o.other(k, a)
        for C in extra:
            if C.P & K.P or C.L & K.L: s |= {('P', p) for p in C.P} | {('L', l) for l in C.L}
        return s
    @staticmethod
    def other(k, a):
        if k in ('on', 'pl'): return {('P', a[0]), ('L', a[1])}
        if k in ('pp', 'mid'): return {('P', p) for p in a}
        if k in ('gap', 'symL'): return {('L', l) for l in a}
        if k == 'sym': return {('P', a[0]), ('P', a[1]), ('L', a[2])}
        if k == 'cpP': return {('P', p) for p in a[:2] + (a[2] if a[3][0] == 'rot' else ())}
        if k == 'cpL': return {('L', p) for p in a[:2]}
        return set()

    # -- clusters
    def seeds(o):
        for k, a, e in o.R:
            if k in ('on', 'pl') and not o.unk(e): yield Cl({a[0]}, {a[1]})
            elif k == 'pp' and not o.unk(e) and math.dist(o.pv[a[0]], o.pv[a[1]]) > EPS: yield Cl(set(a))
            elif k == 'gap' and not o.unk(e): yield Cl((), set(a))
        # placed parallel lines and one point tied to them: rigid but for a slide along the lines
        fam = []
        for l in sorted(o.G.L):
            for f in fam:
                if par(o.lv[l][0], o.lv[f[0]][0]): f.append(l); break
            else: fam.append([l])
        for f in fam:
            if len(f) < 2: continue
            fs = set(f)
            for p in sorted(o.allP - o.G.P):
                if any(k in ('on', 'pl') and a[1] in fs and not o.unk(e) for k, a, e in o.adjP.get(p, ())): yield Cl({p}, fs)

    def mergeable(o, A, B):
        ps = A.P & B.P; ls = A.L & B.L
        ps = list(ps)
        if len(ps) >= 2 and any(math.dist(o.pv[ps[0]], o.pv[q]) > EPS for q in ps[1:]): return True
        if ps and ls: return True
        ls = list(ls)
        if any(not par(o.lv[ls[0]][0], o.lv[x][0]) for x in ls[1:]): return True
        da = {o.D.f(d) for d in A.L | A.D}; db = {o.D.f(d) for d in B.L | B.D}
        if not (da & db): return False
        if ps: return True
        loc = [('l', l) for l in ls[:1]]           # translation by t: each bridge is a locus of t
        for k, a, e in o.R:
            if o.unk(e): continue
            if k in ('on', 'pl'):
                if a[0] in A.P and a[1] in B.L and a[1] not in A.L or a[0] in B.P and a[1] in A.L and a[1] not in B.L:
                    loc.append(('l', a[1]))
            elif k == 'gap':
                if a[0] in A.L and a[1] in B.L or a[1] in A.L and a[0] in B.L: loc.append(('l', a[0]))
            elif k == 'pp':
                if a[0] in A.P and a[1] in B.P or a[1] in A.P and a[0] in B.P:
                    p, q = a if a[0] in A.P and a[1] in B.P else a[::-1]
                    loc.append(('c', (o.pv[p][0] - o.pv[q][0], o.pv[p][1] - o.pv[q][1])))
        for i in range(len(loc)):
            for j in range(i):
                a, b = loc[i], loc[j]
                if a[0] == b[0] == 'l':
                    if not par(o.lv[a[1]][0], o.lv[b[1]][0]): return True
                elif a[0] == b[0]:
                    if math.dist(a[1], b[1]) > EPS: return True
                else: return True
        return False

    def fuse(o):
        ch = False; i = 0
        while i < len(o.C):
            j = i + 1
            while j < len(o.C):
                A, B = o.C[i], o.C[j]
                if o.mergeable(A, B):
                    A.P |= B.P; A.L |= B.L; A.D |= B.D; del o.C[j]; ch = True; j = i + 1
                    if A is o.G: o.steps.append(('M', None, (), False))
                else: j += 1
            i += 1
        return ch

    def close(o):
        """Run the rules to a fixed point."""
        while True:
            ch = o.grow(o.G, o.steps)
            if o.clusters and not o.done():
                for s in list(o.seeds()):
                    if s.P <= o.G.P and s.L <= o.G.L: continue
                    if any(s.P <= C.P and s.L <= C.L for C in o.C): continue
                    o.C.append(s); o.grow(s); ch = True
                for C in o.C[1:]: ch |= o.grow(C)
                ch |= o.fuse()
            if not ch: return

    def done(o): return len(o.G.P) == len(o.allP) and len(o.G.L) == len(o.allL)

    def progress(o): return len(o.G.P) + len(o.G.L)

    def snap(o): return (set(o.known), [Cl(c.P, c.L, c.D) for c in o.C], list(o.D.p), list(o.steps))
    def back(o, s): o.known = set(s[0]); o.C = [Cl(c.P, c.L, c.D) for c in s[1]]; o.G = o.C[0]; o.D.p = list(s[2]); o.steps = list(s[3])

    def run(o, target=None, scalars=()):
        """target: elements (roots) that must be reached; None for all."""
        o.close()
        while o.carry and not (o.done() and all(o.S.f(s) in o.known for s in scalars)):
            if target is not None and target <= o.G.els() and all(o.S.f(s) in o.known for s in scalars): break
            cand = set()
            for k, a, e in o.R:
                u = o.unk(e)
                if len(u) == 1 and 'not parallel yet' not in u and k in ('pp', 'pl', 'gap', 'lin'):
                    s = next(iter(u))
                    if s in o.shared or o.carry == 'any': cand.add(s)
            best = None; base = o.snap(); p0 = o.progress()
            for s in sorted(cand)[:12]:
                o.know(s); o.close(); g = o.progress() - p0
                if g > 0 and (best is None or g > best[0]): best = (g, s)
                o.back(base)
            if best is None: break
            o.know(best[1]); o.guess.append(best[1]); o.close()
        return o


def blocks(m, o, vars_, rows):
    """Irreducible blocks among the unknown variables: [(scalars, pieces, left after linear)]."""
    if not vars_: return []
    pos = {q: i for i, q in enumerate(vars_)}
    dirs = {o.D.f(d) for d in o.G.D | o.G.L}
    cand = []
    for g, res, th, nl, tag in rows:
        v = [q for q in g if q in pos and abs(g[q]) > 1e-9]
        if not v: continue
        if nl or any(o.D.f(o.L.f(l)) not in dirs for l in th if l not in m.kL): lin = False
        else: lin = True
        cand.append((not lin, len(v), v, g))
    cand.sort(key=lambda t: t[:2])
    # an independent subset, linear and short ones first
    B = np.zeros((0, len(vars_))); use = []
    for c in cand:
        a = np.zeros(len(vars_))
        for q in c[2]: a[pos[q]] = c[3][q]
        a /= np.linalg.norm(a)
        b = a - B.T @ (B @ a); b -= B.T @ (B @ b)
        nb = np.linalg.norm(b)
        if nb > 1e-6: B = np.vstack([B, b / nb]); use.append((c, a))
        if len(use) == len(vars_): break
    if len(use) < len(vars_): return None                    # not square: something is free
    A = csr_matrix((np.ones(sum(len(c[2]) for c, _ in use)),
                    ([i for i, (c, _) in enumerate(use) for _ in c[2]],
                     [pos[q] for c, _ in use for q in c[2]])), shape=(len(use), len(vars_)))
    mt = maximum_bipartite_matching(A, perm_type='column')
    if (mt < 0).any(): return None
    n, lab = connected_components(A[:, mt], directed=True, connection='strong')
    out = []
    for b in range(n):
        ix = [i for i in range(len(use)) if lab[i] == b]
        vs = [int(mt[i]) for i in ix]
        pcs = {m.var[vars_[v]][:2] for v in vs}
        pcs = {(k, o.L.f(i) if k == 'L' else i) for k, i in pcs}
        lr = np.array([use[i][1][vs] for i in ix if not use[i][0][0]])
        left = len(vs) - (np.linalg.matrix_rank(lr, tol=1e-7) if len(lr) else 0)
        out.append((len(vs), len(pcs), int(left), sorted(pcs)))
    return out
