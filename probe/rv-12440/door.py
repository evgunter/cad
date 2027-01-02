"""Judge rv12440_door's answers in exact arithmetic over the same bits.  door.py file..."""
import sys, struct
from fractions import Fraction as F
from collections import Counter, defaultdict
import mpmath as mp
mp.mp.dps = 50
def f(h): return struct.unpack(">d", bytes.fromhex(h))[0]
def dot(a, b): return sum(x * y for x, y in zip(a, b))
def m(x): return mp.mpf(x.numerator) / x.denominator
table, ref, bad, far = defaultdict(Counter), defaultdict(Counter), [], defaultdict(float)
for path in sys.argv[1:]:
    for line in open(path):
        head, bits, said = line.rstrip("\n").split(" | ")
        half, sunk, deep, eps, radius = head.split(); eps = float(eps)
        v = [F(f(b)) for b in bits.split()]
        q, d, o, a, k, hi = v[0:3], v[3:6], v[6:9], v[9:12], v[12], v[13]
        w = [x - y for x, y in zip(q, o)]; n = dot(a, a); g = 1 + k * k
        form = lambda x, y: dot(x, y) * n - dot(x, a) * dot(y, a) * g
        A, B, C = form(d, d), form(w, d), form(w, w)
        G = lambda t: (A * t + 2 * B) * t + C
        disc = B * B - A * C
        def depth(t):
            p = [x + y * t for x, y in zip(w, d)]; h = dot(p, a) / mp.sqrt(m(n)) if False else m(dot(p, a)) / mp.sqrt(m(n))
            r = mp.sqrt(m(dot(p, p)) - h * h)
            return (m(k) * abs(h) - r) / mp.sqrt(m(g))
        vertex = min(max(-B / A, F(0)), hi) if A else F(0)
        D = float(depth(vertex)) / eps
        # Exact crossings of the run, and how clear its ends stand.
        roots = []
        if disc > 0 and A:
            s = mp.sqrt(m(disc)); roots = [(-m(B) - s) / m(A), (-m(B) + s) / m(A)]
        on = [r for r in roots if 0 <= r <= m(hi)]
        ends = [float(depth(t)) / eps for t in (F(0), hi)]
        cell = (eps, path.split(".")[-2] if "." in path else path, "sunk" if sunk == "1" else "clear", -6 + int(half) // 2)
        word = said.split()
        # Within ten bands of the wall at an end or at its deepest is the band's own business.
        ill = min(abs(e) for e in ends + [D]) < 10
        if word[0] in ("escalates", "unsettled", "panic", "apex"):
            table[cell]["refused"] += 1; ref[cell][" ".join(word)[:60]] += 1; continue
        got = [mp.mpf(f(b)) for b in word[1:]]
        # A root told is on the run where it is, and off by its distance to the wall there.
        gon = [r for r in got if 0 <= r <= m(hi)]
        wrong = None
        if len(gon) < len(on): wrong = f"{word[0]}: {len(gon)} of {len(on)} crossings"
        elif len(gon) > len(on): wrong = f"{word[0]}: {len(gon)} for {len(on)} crossings"
        for r in gon:
            off = abs(float(depth(F(f(word[1:][[mp.mpf(f(b)) for b in word[1:]].index(r)]))))) / eps
            far[cell] = max(far[cell], off)
            if off > 1: wrong = wrong or f"{word[0]}: a root {off:.1f} eps off the wall"
        # A crossing within a band of an end may be read on either side of it.
        if wrong and ill: table[cell]["ill, parted"] += 1; continue
        table[cell]["wrong" if wrong else ("right, a crossing" if on else "right, none")] += 1
        if wrong: bad.append((D, cell, wrong, line.strip(), ends)); ref[cell]["WRONG " + wrong] += 1
for c in sorted(table):
    t = table[c]
    print(f"{c[0]:.2e} {c[1]:>6} {c[2]:>5} 1e{c[3]}  {sum(t.values()):6}  {dict(t)}  root off {far[c]:.2e} eps  {dict(ref[c])}")
for b in sorted(bad, key=lambda b: abs(b[0]))[:12]: print(b)
