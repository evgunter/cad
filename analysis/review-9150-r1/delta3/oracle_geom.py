#!/usr/bin/env python3
"""Review 9150 r1: exact/80-digit oracle of Position/ConicPoly dumps (review_probe.rs).
Usage: oracle_geom.py DUMP [stride] [nsamp]"""
import sys, math, collections, os
from fractions import Fraction
import mpmath as mp
mp.mp.dps = 70
M = mp.mpf
def mf(tok): return M(Fraction(float(tok)))  # exact
NEWFOLD = bool(os.environ.get('NEWFOLD'))
BINOM = [[math.comb(n, k) for k in range(5)] for n in range(5)]

class Jet:  # derivatives 0..4 in theta
    __slots__ = ("d",)
    def __init__(s, d): s.d = d
    def __add__(s, o): return Jet([x + y for x, y in zip(s.d, o.d)])
    def __sub__(s, o): return Jet([x - y for x, y in zip(s.d, o.d)])
    def __mul__(s, o):
        if not isinstance(o, Jet): return Jet([x * o for x in s.d])
        return Jet([sum(BINOM[n][k] * s.d[k] * o.d[n - k] for k in range(n + 1)) for n in range(5)])
    __rmul__ = __mul__
class Poly:  # polynomial in t
    __slots__ = ("c",)
    def __init__(s, c): s.c = c
    def __add__(s, o):
        n = max(len(s.c), len(o.c)); a = s.c + [M(0)] * (n - len(s.c)); b = o.c + [M(0)] * (n - len(o.c))
        return Poly([x + y for x, y in zip(a, b)])
    def __sub__(s, o): return s + (o * M(-1))
    def __mul__(s, o):
        if not isinstance(o, Poly): return Poly([x * o for x in s.c])
        r = [M(0)] * (len(s.c) + len(o.c) - 1)
        for i, x in enumerate(s.c):
            for j, y in enumerate(o.c): r[i + j] += x * y
        return Poly(r)
    __rmul__ = __mul__

def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def form(kind, X, n, w):
    """X: 3-vector of algebra elements (P - o, homogenised)."""
    if kind == "H": return dot(X, n)
    if kind == "S": return dot(X, X)
    def wall():
        al = dot(X, w); Y = [X[i] - al * w[i] for i in range(3)]; return dot(Y, Y)
    if kind == "W": return wall()
    if kind == "C":
        h = dot(X, w); return wall() - (h * h) * M("0.25")
    if kind == "Q":
        s = dot(X, X); return s * s
    if kind == "K":
        al = mf(os.environ["ALPHA"]); per = mf(os.environ["PER"]); h = dot(X, w)
        return (wall() * (mp.cos(al) ** 2) - (h * h) * (mp.sin(al) ** 2)) * (1 / per)
    raise KeyError(kind)
DEG = {"K": 2, "H": 1, "S": 2, "W": 2, "C": 2, "Q": 4}

class Conic:
    def __init__(s, t):
        f = [mf(x) for x in t]
        s.S, s.u, s.v, s.ax = f[0:3], f[3:6], f[6:9], f[9:12]
        s.a, s.b = f[12], f[13]
        s.arc = float(t[14]) != 9.0
        s.c0, s.s0 = (f[14], f[15]) if s.arc else (M(0), M(0))
        s.af = float(t[12]); s.circle = t[16] == "1"
        s.U = [s.a * x for x in s.u]; s.V = [s.b * x for x in s.v]
    def hold(s):
        return ("circle" if s.circle else "centre") if not s.arc else "arc(%g,%g)" % (float(s.c0), float(s.s0))
    def X_jet(s, o, th):
        c, sn = mp.cos(th), mp.sin(th)
        k = Jet([c - s.c0, -sn, -c, sn, c]); g = Jet([sn - s.s0, c, -sn, -c, sn])
        return [Jet([s.S[i] - o[i], M(0), M(0), M(0), M(0)]) + k * s.U[i] + g * s.V[i] for i in range(3)]
    def X_half(s, o, an):
        c, sn = mp.cos(an), mp.sin(an)
        K = Poly([c - s.c0, -2 * sn, -(c + s.c0)]); G = Poly([sn - s.s0, 2 * c, -(sn + s.s0)])
        L = Poly([M(1), M(0), M(1)])
        return [L * (s.S[i] - o[i]) + K * s.U[i] + G * s.V[i] for i in range(3)]

def main():
    path = sys.argv[1]; stride = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    nsamp = int(sys.argv[3]) if len(sys.argv) > 3 else 96
    conics, sites = {}, {}
    stats = collections.defaultdict(lambda: [0.0, None, 0])  # key -> [max ratio, witness, count]
    loose = collections.defaultdict(list)
    def rec(key, ratio, wit):
        s = stats[key]; s[2] += 1
        if ratio > s[0]: s[0] = ratio; s[1] = wit
    turn = {}; jetmax = collections.defaultdict(lambda: [M(0), M(0)])
    cache = {}
    def ctx(tag):
        sc, site, kind = tag.split(":"); ci = int(site.split(".")[0])
        return sc, conics[ci], sites[site], kind, ci
    def F(tag, th):
        key = (tag[2:], th)
        if key not in cache:
            sc, C, (o, n, w), kind, ci = ctx(tag)
            cache[key] = form(kind, C.X_jet(o, th), n, w).d
        return cache[key]
    def grp(tag):
        sc, C, _, kind, ci = ctx(tag)
        return (sc, kind, C.hold(), "%.0e" % C.af, meta[0])
    def below(x, lo): return max(M(0), M(lo) - x)   # how far bound lo is above x (violation if >0)
    meta = [""]
    for line in open(path):
        t = line.split()
        if t[0] in ("REFUSED", "ADMITTED"): print(line.strip()); continue
        if t[0] == "META": meta[0] = " ".join(t[1:]); continue
        if t[0] == "CONIC":
            ci = int(t[1]); keep = (ci % stride == 0)
            if keep: conics[ci] = Conic(t[2:])
            cache.clear(); continue
        if t[0] == "SITE":
            if int(t[1].split(".")[0]) in conics:
                f = [mf(x) for x in t[2:]]; sites[t[1]] = (f[0:3], f[3:6], f[6:9])
            continue
        if t[0] == "POINT":
            if int(t[1]) in conics:
                C = conics[int(t[1])]
                rec(("POINT-bits-differ", C.hold(), "%.0e" % C.af), 1.0 - float(t[3]), (t[1], t[2], t[4]))
            continue
        tag = t[1]
        if int(tag.split(":")[1].split(".")[0]) not in conics: continue
        sc, C, (o, n, w), kind, ci = ctx(tag); g = grp(tag)
        if t[0] == "JET":
            th = mf(t[2]); ex = F(tag, th); x = [M(Fraction(float(v))) for v in t[3:]]
            for k in range(4):
                vlo, vhi, elo, ehi = x[4 * k: 4 * k + 4]
                dist = max(vlo - ex[k], ex[k] - vhi, M(0))
                ratio = float(dist / ehi) if ehi > 0 else (0.0 if dist == 0 else float("inf"))
                rec(("JET%d" % k,) + g, ratio, (tag, t[2], float(dist), float(ehi)))
                if k == 0 and kind == "H":
                    u = M(2) ** -53
                    d0 = [C.S[i] - o[i] for i in range(3)]; h0 = dot(d0, n); p0 = dot(C.U, n); q0 = dot(C.V, n)
                    kap = mp.cos(th) - C.c0; sig = mp.sin(th) - C.s0
                    b1 = ehi - u * abs(h0)
                    b2 = ehi - 2 * u * (abs(p0 * kap) + abs(q0 * sig))
                    rec(("EQUIV H value / (bound - const charge)",) + g, float(dist / b1) if b1 > 0 else (0.0 if dist == 0 else 9e9), (tag, t[2], float(dist), float(b1)))
                    rec(("EQUIV H value / (bound - pair own)",) + g, float(dist / b2) if b2 > 0 else (0.0 if dist == 0 else 9e9), (tag, t[2], float(dist), float(b2)))
                if k == 0:
                    loose[g].append(float(ehi / max(abs(ex[0]) , M(10) ** -300)) if False else float(dist / ehi) if ehi > 0 else 0.0)
                    jm = jetmax[tag]; jm[0] = max(jm[0], dist); jm[1] = max(jm[1], ehi)
        elif t[0] == "TURN":
            x = [float(v) for v in t[2:]]
            lo, hi, noise = x[1], x[2], x[5]  # lo.hi, hi.lo, noise.hi  (conservative ends)
            lo, hi = x[0], x[3]
            noise_hi = x[5]; dn = [x[10 + 2 * k + 1] for k in range(5)]
            turn[tag] = dn
            mn = [None, None]; dmax = [M(0)] * 5
            for i in range(nsamp):
                th = M(-mp.pi) + 2 * mp.pi * i / nsamp
                d = form(kind, C.X_jet(o, th), n, w).d
                mn[0] = d[0] if mn[0] is None else min(mn[0], d[0]); mn[1] = d[0] if mn[1] is None else max(mn[1], d[0])
                for k in range(5): dmax[k] = max(dmax[k], abs(d[k]))
            scale = max(abs(mn[0]), abs(mn[1]), M(10) ** -300)
            rec(("TURN-range-short(rel sup)",) + g, float(max(M(lo) - mn[0], mn[1] - M(hi), 0) / scale), (tag, lo, hi, float(mn[0]), float(mn[1])))
            for k in range(5):
                rec(("TURN-d%d-short(rel)" % k,) + g, float(max(dmax[k] - M(dn[k]), 0) / max(dmax[k], M(10) ** -300)), (tag, dn[k], float(dmax[k])))
            jm = jetmax[tag]
            rec(("NOISE: jet |v-exact|max / noise",) + g, float(jm[0] / M(noise_hi)) if noise_hi > 0 else float("inf"), (tag, float(jm[0]), noise_hi))
            rec(("NOISE: jet bound max / noise",) + g, float(jm[1] / M(noise_hi)) if noise_hi > 0 else float("inf"), (tag, float(jm[1]), noise_hi))
        elif t[0] == "WIN":
            t0, t1 = mf(t[2]), mf(t[3]); x = [float(v) for v in t[4:]]
            lo, hi = x[0], x[3]; dn = [x[4 + 2 * k + 1] for k in range(4)]
            ns = 24; dmax = [M(0)] * 5; viol = M(0); sc_ = M(10) ** -300
            for i in range(ns + 1):
                th = t0 + (t1 - t0) * i / ns
                d = form(kind, C.X_jet(o, th), n, w).d
                viol = max(viol, M(lo) - d[0], d[0] - M(hi)); sc_ = max(sc_, abs(d[0]))
                for k in range(5): dmax[k] = max(dmax[k], abs(d[k]))
            rec(("WIN-range-short(abs/|F|)",) + g, float(viol / sc_), (tag, t[2], t[3], lo, hi, float(viol)))
            for k in range(1, 5):
                rec(("WIN-d%d-short(rel)" % k,) + g, float(max(dmax[k] - M(dn[k - 1]), 0) / max(dmax[k], M(10) ** -300)), (tag, t[2], t[3], dn[k - 1], float(dmax[k])))
                if tag in turn:
                    rec(("WIN-d%d-over-turn" % k,) + g, max(dn[k - 1] / turn[tag][k] - 1.0, 0.0) if turn[tag][k] > 0 else 0.0, (tag, t[2], t[3], dn[k - 1], turn[tag][k]))
        elif t[0] == "HALF":
            an = mf(t[2]); ex = form(kind, C.X_half(o, an), n, w).c
            got = [float(v) for v in t[3::2]]
            for k in range(2 * DEG[kind] + 1):
                err = abs(M(Fraction(got[k])) - ex[k])
                near = "near" if abs(float(t[2]) - (math.atan2(float(C.s0), float(C.c0)) if C.arc else 0.7)) < 1e-3 else "far"
                rec(("HALF a%d abs err (%s)" % (k, near),) + g, float(err), (tag, t[2], got[k], float(ex[k])))
        elif t[0] == "HALFR":
            an = mf(t[2]); ex = form(kind, C.X_half(o, an), n, w).c
            for k in range(2 * DEG[kind] + 1):
                v, e = mf(t[3 + 2 * k]), mf(t[4 + 2 * k]); dist = abs(v - ex[k])
                rec(("HALFR a%d |value-exact| / bound" % k,) + g, float(dist / e) if e > 0 else (0.0 if dist == 0 else float("inf")), (tag, t[2], float(dist), float(e)))
        elif t[0] == "EXT":
            if kind != "H": continue
            t0, t1 = mf(t[2]), mf(t[3]); x = [mf(v) for v in t[4:8]]
            d0 = [C.S[i] - o[i] for i in range(3)]; h0 = dot(d0, n); p0 = dot(C.U, n); q0 = dot(C.V, n)
            fv = lambda th: h0 + p0 * (mp.cos(th) - C.c0) + q0 * (mp.sin(th) - C.s0)
            cand = [fv(t0), fv(t1)]; phi = mp.atan2(q0, p0)
            for base in (phi, phi + mp.pi):
                kk = mp.ceil((t0 - base) / (2 * mp.pi)); th = base + 2 * mp.pi * kk
                while th <= t1: cand.append(fv(th)); th += 2 * mp.pi
            wide = "wide" if float(t1 - t0) > math.pi else "narrow"
            for nm, exv, v, e in (("lo", min(cand), x[0], x[1]), ("hi", max(cand), x[2], x[3])):
                dist = abs(v - exv)
                rec(("EXT %s %s |value-exact|/bound" % (wide, nm),) + g, float(dist / e) if e > 0 else (0.0 if dist == 0 else float("inf")), (tag, t[2], t[3], float(dist), float(e)))
        elif t[0] == "SPLIT":
            amp, rest = float(t[3]), float(t[5])
            X1 = [C.S[i] - o[i] for i in range(3)]
            def P(vec):
                if kind == "S": return vec
                al = dot(vec, w); return [vec[i] - al * w[i] for i in range(3)]
            def coeffs():
                d, U, V = P(X1), P(C.U), P(C.V)
                c = {(0, 0): dot(d, d), (1, 0): 2 * dot(d, U), (0, 1): 2 * dot(d, V), (2, 0): dot(U, U), (1, 1): 2 * dot(U, V), (0, 2): dot(V, V)}
                if kind == "C":
                    h0, hp, hq = dot(X1, w), dot(C.U, w), dot(C.V, w); q = M("0.25")
                    c[(0, 0)] -= q * h0 * h0; c[(1, 0)] -= q * 2 * h0 * hp; c[(0, 1)] -= q * 2 * h0 * hq
                    c[(2, 0)] -= q * hp * hp; c[(1, 1)] -= q * 2 * hp * hq; c[(0, 2)] -= q * hq * hq
                return c
            c = coeffs(); A = c[(2, 0)] - c[(0, 2)]; B = c[(1, 1)]; m = (c[(2, 0)] + c[(0, 2)]) / 2
            sup = M(0)
            for i in range(720):
                th = M(-mp.pi) + 2 * mp.pi * i / 720
                k_, s_ = mp.cos(th) - C.c0, mp.sin(th) - C.s0
                sup = max(sup, abs(A / 2 * mp.cos(2 * th) + B / 2 * mp.sin(2 * th)) if NEWFOLD else abs(A / 2 * (k_ * k_ - s_ * s_) + B * k_ * s_))
            rec(("SPLIT true sup / rest",) + g, float(sup / M(rest)) if rest > 0 else (0.0 if sup == 0 else float("inf")), (tag, float(sup), rest))
            rec(("SPLIT amp rel err",) + g, float(abs(mp.sqrt(A * A / 4 + B * B / 4) - M(amp)) / max(M(amp), M(10) ** -300)), (tag, amp))
            defect = 1 - C.c0 ** 2 - C.s0 ** 2 if C.arc else M(0)
            f1 = (c[(0, 0)] + (m if not C.arc else m * defect), c[(1, 0)] - 2 * m * C.c0, c[(0, 1)] - 2 * m * C.s0)
            if NEWFOLD:
                kc, ks = C.c0, C.s0
                f1 = (c[(0, 0)] + m - c[(2, 0)] * kc * kc - c[(0, 2)] * ks * ks - c[(1, 1)] * kc * ks, c[(1, 0)] - 2 * c[(2, 0)] * kc - c[(1, 1)] * ks, c[(0, 1)] - 2 * c[(0, 2)] * ks - c[(1, 1)] * kc)
            sites[("first", tag)] = f1
        elif t[0] == "FIRST":
            f1 = sites[("first", tag)]; th = mf(t[2])
            ex = f1[0] + f1[1] * (mp.cos(th) - C.c0) + f1[2] * (mp.sin(th) - C.s0)
            vlo, vhi, ehi = mf(t[3]), mf(t[4]), mf(t[6])
            dist = max(vlo - ex, ex - vhi, M(0))
            rec(("SPLIT first value / bound",) + g, float(dist / ehi) if ehi > 0 else (0.0 if dist == 0 else float("inf")), (tag, t[2], float(dist), float(ehi)))
        elif t[0] == "FEXT":
            if kind == "H":
                d = [C.S[i] - o[i] for i in range(3)]; f1 = (dot(d, n), dot(C.U, n), dot(C.V, n))
            elif ("first", tag) in sites: f1 = sites[("first", tag)]
            else: continue
            amp = mp.sqrt(f1[1] ** 2 + f1[2] ** 2); base = f1[0] - f1[1] * C.c0 - f1[2] * C.s0
            x = [mf(v) for v in t[2:]]
            for nm, exv, (vlo, vhi, _, ehi) in (("lo", base - amp, x[0:4]), ("hi", base + amp, x[4:8])):
                dist = max(vlo - exv, exv - vhi, M(0))
                rec(("EXTREMES %s / bound" % nm,) + g, float(dist / ehi) if ehi > 0 else (0.0 if dist == 0 else float("inf")), (tag, float(dist), float(ehi), float(exv)))
    # report: per check, worst over groups; list groups with ratio > 1 (or abs for HALF)
    by = collections.defaultdict(list)
    for key, (r, wit, cnt) in stats.items(): by[key[0]].append((r, key[1:], wit, cnt))
    for chk in sorted(by):
        rows = sorted(by[chk], key=lambda z: -z[0])
        tot = sum(z[3] for z in rows)
        print("== %s: n=%d worst=%.4g" % (chk, tot, rows[0][0]))
        if os.environ.get("ALLROWS"):
            for r, k, wit, cnt in sorted(rows, key=lambda z: str(z[1])): print("   %.12g %s n=%d wit=%s" % (r, k, cnt, wit))
            continue
        show = rows[:6] if ("HALF" in chk or "NOISE" in chk or "SPLIT true" in chk) else [z for z in rows if z[0] > 1.0][:8] or rows[:2]
        for r, k, wit, cnt in show: print("   %.4g %s  wit=%s" % (r, k, wit))
main()
