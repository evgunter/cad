"""Writes one fixture of `a_printed_rim_is_read_on_its_own_stretch.rs` to stdout (its rows say with what arguments)."""

import itertools
import numpy as np
import os.path
import re
import sys
from math import comb

BASE = os.path.join(
    os.path.dirname(__file__), "../../../../step-export/tests/fixtures/cut_cylinder.step"
)

g = float(sys.argv[1])
mode = sys.argv[2]
unc = sys.argv[3]

COL = np.array([(-1, 0), (-0.5, 1.5), (0.5, 1.5), (1, 0)], float)
FULL = ([tuple(p) for p in COL], [0, 1], [4, 4], 3)


def B(n, t):
    return np.array([comb(n, k) * t**k * (1 - t) ** (n - k) for k in range(n + 1)])


def C(t):
    return B(3, t) @ COL


def piece(x, y):  # degree 9: the column over x..y, still at each end
    ts = np.linspace(0, 1, 10)
    A = np.array([B(9, t) for t in ts])
    q = np.linalg.solve(A, np.array([C(x + (y - x) * t * t * (3 - 2 * t)) for t in ts]))
    q[0] = q[1] = C(x)
    q[-1] = q[-2] = C(y)
    return [tuple(p) for p in q]


stops = {"zig": [0, 0.7, 0.3, 1], "fwd": [0, 0.3, 0.2, 0.8, 0.7, 1], "cut": [0, 1], "full": [0, 1]}[
    mode
]
ps = [piece(x, y) for x, y in itertools.pairwise(stops)]
ctl = [ps[0][0]]
for p in ps:
    ctl += p[1:-1]
ctl.append(ps[-1][-1])
n = len(ps)
CUT = (ctl, list(range(n + 1)), [10] + [8] * (n - 1) + [10], 9)
L = []


def E(s):
    L.append(s)
    return "#%d" % len(L)


def f(x):
    return repr(float(x))


def pt(x, y, z):
    return E("CARTESIAN_POINT('', (%s, %s, %s))" % (f(x), f(y), f(z)))


def d(*v):
    return E("DIRECTION('', (%s, %s, %s))" % tuple(map(f, v)))


def vtx(*p):
    return E("VERTEX_POINT('', %s)" % pt(*p))


def bs(sp, z):
    ctl, kn, m, deg = sp
    return E(
        "B_SPLINE_CURVE_WITH_KNOTS('', %d, (%s), .UNSPECIFIED., .F., .F., (%s), (%s), .UNSPECIFIED.)"
        % (
            deg,
            ", ".join(pt(x, y, z) for x, y in ctl),
            ", ".join(map(str, m)),
            ", ".join(map(f, kn)),
        )
    )


def line(a, b):
    v = [q - p for p, q in zip(a, b, strict=True)]
    n = sum(x * x for x in v) ** 0.5
    return E("LINE('', %s, %s)" % (pt(*a), E("VECTOR('', %s, 1.0)" % d(*[x / n for x in v]))))


P = [(-1, 0), (1, 0), (1, -1), (-1, -1)]
V = [[vtx(x, y, z) for x, y in P] for z in (0, 1)]
rim = []
use = FULL if mode == "full" else CUT
for z in (0, 1):
    es = [E("EDGE_CURVE('', %s, %s, %s, .T.)" % (V[z][0], V[z][1], bs(use, z)))]
    for i in (1, 2, 3):
        j = (i + 1) % 4
        es.append(
            E("EDGE_CURVE('', %s, %s, %s, .T.)" % (V[z][i], V[z][j], line((*P[i], z), (*P[j], z))))
        )
    rim.append(es)
up = [
    E("EDGE_CURVE('', %s, %s, %s, .T.)" % (V[0][i], V[1][i], line((*P[i], 0), (*P[i], 1))))
    for i in range(4)
]


def oe(e, s):
    return E("ORIENTED_EDGE('', *, *, %s, %s)" % (e, ".T." if s else ".F."))


def face(oes, surf, s=True):
    b = E("FACE_OUTER_BOUND('', %s, .T.)" % E("EDGE_LOOP('', (%s))" % ", ".join(oes)))
    return E("ADVANCED_FACE('', (%s), %s, %s)" % (b, surf, ".T." if s else ".F."))


def plane(o, n, x):
    return E("PLANE('', %s)" % E("AXIS2_PLACEMENT_3D('', %s, %s, %s)" % (pt(*o), d(*n), d(*x))))


F = []
# the outline runs clockwise seen from +z (over the top from -x to +x)
F.append(
    face(
        [oe(e, True) for e in rim[1]][::1][::1] and [oe(e, False) for e in rim[1][::-1]],
        plane((0, 0, 1), (0, 0, 1), (1, 0, 0)),
    )
)
F.append(face([oe(e, True) for e in rim[0]], plane((0, 0, 0), (0, 0, -1), (1, 0, 0))))
for i in range(4):
    j = (i + 1) % 4
    loop = [oe(rim[0][i], False), oe(up[i], True), oe(rim[1][i], True), oe(up[j], False)]
    if i == 0:
        ctl, kn, m, _ = FULL
        net = ", ".join("(%s)" % ", ".join(pt(x, y, z) for x, y in ctl) for z in (0, 1))
        # u along z, v along the outline; du x dv = z x t
        s = E(
            "B_SPLINE_SURFACE_WITH_KNOTS('', 1, 3, (%s), .UNSPECIFIED., .F., .F., .F., (2, 2), (%s), (0.0, 1.0), (%s), .UNSPECIFIED.)"
            % (net, ", ".join(map(str, m)), ", ".join(map(f, kn)))
        )
        F.append(face(loop, s, True))
    else:
        a, b = P[i], P[j]
        t = (b[0] - a[0], b[1] - a[1])
        n = (-t[1], t[0], 0)
        size = (n[0] ** 2 + n[1] ** 2) ** 0.5
        F.append(face(loop, plane((*a, 0), (n[0] / size, n[1] / size, 0), (0, 0, 1)), True))
E("MANIFOLD_SOLID_BREP('omega', %s)" % E("CLOSED_SHELL('', (%s))" % ", ".join(F)))
solid = "#%d" % len(L)
ctx = open(BASE).read().split("ENDSEC;\nDATA;")[1]
tail = ctx[ctx.index("#84 =") :]

off = len(L) - 83
tail = re.sub(r"#(\d+)", lambda m: "#%d" % (int(m[1]) + off), tail)
tail = re.sub(r"LENGTH_MEASURE\([^)]*\)", "LENGTH_MEASURE(%s)" % unc, tail)
head = open(BASE).read().split("#1 =")[0]
print(head + "".join("#%d = %s;\n" % (i + 1, s) for i, s in enumerate(L)) + tail, end="")
