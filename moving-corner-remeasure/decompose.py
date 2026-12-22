#!/usr/bin/env python3
"""How much of a cap reading's width is the members' and how much the formula's.
decompose.py Tip lo hi u0 u1 v0 v1 : the cap `1v1` cell over the notch's tip.
Re-computes `present_plane`'s two-line corner arithmetic (`pieces`' reflex arm:
the cone's `x·l` short of the far end, its determinant, the ray's lean off each
edge) three ways, in plain f64 interval arithmetic (no outward rounding):
  members  the hull, over 2,001 members, of the reading at that member's exact
           corner over the cell (each member's own range, exact for `x`, which is
           affine in the cell's point);
  one      the widest single member's range;
  separate each input (the corner, the two far vectors) its tightest enclosure
           over the family, the kernel's formula run on those."""
import math, sys
class I:
    def __init__(s, a, b=None): s.a, s.b = float(a), float(a if b is None else b)
    def c(o): return o if isinstance(o, I) else I(o)
    def __add__(s, o): o = I.c(o); return I(s.a + o.a, s.b + o.b)
    __radd__ = __add__
    def __neg__(s): return I(-s.b, -s.a)
    def __sub__(s, o): return s + (-I.c(o))
    def __rsub__(s, o): return I.c(o) - s
    def __mul__(s, o):
        o = I.c(o); p = [s.a*o.a, s.a*o.b, s.b*o.a, s.b*o.b]; return I(min(p), max(p))
    __rmul__ = __mul__
    def __truediv__(s, o):
        o = I.c(o)
        if o.a <= 0 <= o.b: return I(-math.inf, math.inf)
        return s * I(1/o.b, 1/o.a)
    def sq(s):
        lo = 0 if s.a <= 0 <= s.b else min(s.a**2, s.b**2); return I(lo, max(s.a**2, s.b**2))
    def rt(s): return I(math.sqrt(s.a), math.sqrt(s.b))
    def __repr__(s): return f"[{s.a:.4g}, {s.b:.4g}]"
def read(o, a, b, cell):
    ln = lambda w: (w[0].sq() + w[1].sq()).rt(); un = lambda w: (w[0]/ln(w), w[1]/ln(w))
    # The face lies left of the walk 3.0-edge order: in -> tip -> out; e1 = the right edge (far (2, 2)), e2 the left (far (1, 2)).
    n1, n2 = (a[1], -a[0]), (-b[1], b[0])
    u1, u2 = un(n1), un(n2); r = (u1[0]+u2[0], u1[1]+u2[1])
    dot = lambda p, q: p[0]*q[0] + p[1]*q[1]
    lean = [dot(r, u) / ln(r) for u in (u1, u2)]
    ry = un(r); out = dict(o=o, a=a, lean=lean)
    for k, e in (("e1", a), ("e2", b)):
        l = ln(e); rr = (ry[0]*l, ry[1]*l); det = e[0]*rr[1] - e[1]*rr[0]
        d = (cell[0]-o[0], cell[1]-o[1]); x = (d[0]*rr[1] - d[1]*rr[0]) / det
        out[k] = dict(det=det, x=x, left=(1-x)*l)
    return out
tip = {"Down": lambda t: (1.5, t), "Corner": lambda t: (3-t, t), "Right": lambda t: (3-t, 1.0)}[sys.argv[1]]
lo, hi, u0, u1, v0, v1 = map(float, sys.argv[2:8]); cell = (I(u0, u1), I(v0, v1))
far1, far2 = (2.0, 2.0), (1.0, 2.0); N = 2000; hull = {}; wide = {}
def at(t, c):
    p = tip(t); o = (I(p[0]), I(p[1]))
    return read(o, (I(far1[0]-p[0]), I(far1[1]-p[1])), (I(far2[0]-p[0]), I(far2[1]-p[1])), c)
def put(k, a, b):
    h = hull.get(k); hull[k] = (a, b) if h is None else (min(a, h[0]), max(b, h[1])); wide[k] = max(wide.get(k, 0), b - a)
for i in range(N + 1):
    t = lo + (hi - lo) * i / N
    cs = [at(t, (I(u), I(v))) for u in (u0, u1) for v in (v0, v1)]
    for e in ("e1", "e2"):
        for q in ("det", "x", "left"): v = [c[e][q].a for c in cs]; put((e, q), min(v), max(v))
    for j in (0, 1): put(("ray", f"lean{j+1}"), cs[0]["lean"][j].a, cs[0]["lean"][j].a)
P = [tip(lo), tip(hi)]; o = tuple(I(min(p[k] for p in P), max(p[k] for p in P)) for k in (0, 1))
S = read(o, tuple(far1[k] - o[k] for k in (0, 1)), tuple(far2[k] - o[k] for k in (0, 1)), cell)
print("corner", o)
for (e, q), h in hull.items():
    s = S["lean"][int(q[-1]) - 1] if e == "ray" else S[e][q]
    print(f"{e} {q}: members [{h[0]:.4g}, {h[1]:.4g}] (one member at most {wide[(e, q)]:.3g} wide) | separate enclosures {s}")
