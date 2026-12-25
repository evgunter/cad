"""Writes one fixture of `a_printed_rim_is_read_on_its_own_stretch.rs` to stdout (its rows say with what arguments).

A prism on a wall of the given kind (`wave`, `weights`, `two` walls on one rim, or `closed`), each rim
control printed up to the last argument off the wall's: kind, seed, degree, amplitude, uncertainty, nudge
and, where it stands off the origin, how far along x (or `x,y,z`),
how far the middle control of the second rim is pushed along y besides,
and the scale it is written at."""

import math
import os.path
import random
import re
import sys

BASE = os.path.join(
    os.path.dirname(__file__), "../../../../step-export/tests/fixtures/cut_cylinder.step"
)

kind, seed, deg, amp, eps, nud = (
    sys.argv[1],
    int(sys.argv[2]),
    int(sys.argv[3]),
    float(sys.argv[4]),
    float(sys.argv[5]),
    float(sys.argv[6]),
)
R = random.Random(seed * 1009 + deg)  # noqa: S311 — a pinned seed, no secret
L = []


def E(s):
    L.append(s)
    return "#%d" % len(L)


def f(x):
    return repr(float(x))


OFF = [float(x) for x in sys.argv[7].split(",")] if len(sys.argv) > 7 else [0.0]
OFF += [0.0] * (3 - len(OFF))
PUSH = float(sys.argv[8]) if len(sys.argv) > 8 else 0.0
SCALE = float(sys.argv[9]) if len(sys.argv) > 9 else 1.0


def pt(p):
    at = tuple(f(x * SCALE + off) for x, off in zip(p, OFF, strict=True))
    return E("CARTESIAN_POINT('', (%s, %s, %s))" % at)


def d(v):
    return E("DIRECTION('', (%s, %s, %s))" % tuple(map(f, v)))


def vtx(p):
    return E("VERTEX_POINT('', %s)" % pt(p))


def knots(n, p):
    m = n - p
    ms = [p + 1] + [1] * (m - 1) + [p + 1]
    return ms, [float(i) for i in range(m + 1)]


def bcurve(c, w=None):
    ms, ks = knots(len(c), deg)
    ids = ", ".join(pt(q) for q in c)
    a = "(%s), (%s), .UNSPECIFIED." % (", ".join(map(str, ms)), ", ".join(map(f, ks)))
    if w is None:
        return E(
            "B_SPLINE_CURVE_WITH_KNOTS('', %d, (%s), .UNSPECIFIED., .F., .F., %s)" % (deg, ids, a)
        )
    return E(
        "( BOUNDED_CURVE() B_SPLINE_CURVE(%d, (%s), .UNSPECIFIED., .F., .F.) B_SPLINE_CURVE_WITH_KNOTS(%s) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((%s)) REPRESENTATION_ITEM('') )"
        % (deg, ids, a, ", ".join(map(f, w)))
    )


def bsurf(rows, w=None):
    ms, ks = knots(len(rows[0]), deg)
    net = ", ".join("(%s)" % ", ".join(pt(q) for q in r) for r in rows)
    a = "(2, 2), (%s), (0.0, 1.0), (%s), .UNSPECIFIED." % (
        ", ".join(map(str, ms)),
        ", ".join(map(f, ks)),
    )
    if w is None:
        return E(
            "B_SPLINE_SURFACE_WITH_KNOTS('', 1, %d, (%s), .UNSPECIFIED., .F., .F., .F., %s)"
            % (deg, net, a)
        )
    ww = "(%s)" % ", ".join(map(f, w))
    return E(
        "( BOUNDED_SURFACE() B_SPLINE_SURFACE(1, %d, (%s), .UNSPECIFIED., .F., .F., .F.) B_SPLINE_SURFACE_WITH_KNOTS(%s) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE((%s, %s)) REPRESENTATION_ITEM('') SURFACE() )"
        % (deg, net, a, ww, ww)
    )


def line(a, b):
    v = [q - p for p, q in zip(a, b, strict=True)]
    n = math.sqrt(sum(x * x for x in v))
    return E("LINE('', %s, %s)" % (pt(a), E("VECTOR('', %s, 1.0)" % d([x / n for x in v]))))


def edge(a, b, c):
    return E("EDGE_CURVE('', %s, %s, %s, .T.)" % (a, b, c))


def oe(e, s):
    return E("ORIENTED_EDGE('', *, *, %s, %s)" % (e, ".T." if s else ".F."))


def face(oes, surf):
    return E(
        "ADVANCED_FACE('', (%s), %s, .T.)"
        % (E("FACE_OUTER_BOUND('', %s, .T.)" % E("EDGE_LOOP('', (%s))" % ", ".join(oes))), surf)
    )


def plane(o, n, x):
    return E("PLANE('', %s)" % E("AXIS2_PLACEMENT_3D('', %s, %s, %s)" % (pt(o), d(n), d(x))))


def nudge(c, z):
    return [
        (
            *(
                q
                if i in (0, len(c) - 1)
                else (q[0] + R.uniform(-nud, nud), q[1] + R.uniform(-nud, nud))
            ),
            z,
        )
        for i, q in enumerate(c)
    ]


F = []
if kind in ("wave", "weights", "two"):
    N = R.randint(deg + 3, deg + 9)
    W = [10 ** R.uniform(-0.5, 0.5) for _ in range(N)] if kind == "weights" else None
    if W:
        W[0] = W[-1] = 1.0
    c = (
        [(-1.0, 0.0)]
        + [
            (-1 + 2 * (i + R.uniform(-0.3, 0.3)) / (N - 1), R.uniform(-amp, amp))
            for i in range(1, N - 1)
        ]
        + [(1.0, 0.0)]
    )
    zs = [0.0, 1.0] if kind != "two" else [0.0, 1.0, 2.0]

    def sh(z):
        return max(0.0, z - 1) * 0.3

    def P(z):
        return [(-1.0, sh(z)), (1.0, sh(z)), (1.0, -9.0), (-1.0, -9.0)]

    def C(z):
        return [(x, y + sh(z)) for x, y in c]

    V = [[vtx((*p, z)) for p in P(z)] for z in zs]

    def push(q, k):
        return [
            (x, y + (PUSH if k == 1 and i == len(q) // 2 else 0.0), z)
            for i, (x, y, z) in enumerate(q)
        ]

    rim = [edge(V[k][0], V[k][1], bcurve(push(nudge(C(z), z), k), W)) for k, z in enumerate(zs)]
    top = len(zs) - 1
    cap = {
        k: [
            edge(
                V[k][i],
                V[k][(i + 1) % 4],
                line((*P(zs[k])[i], zs[k]), (*P(zs[k])[(i + 1) % 4], zs[k])),
            )
            for i in (1, 2, 3)
        ]
        for k in (0, top)
    }
    up = [
        [
            edge(V[k][i], V[k + 1][i], line((*P(zs[k])[i], zs[k]), (*P(zs[k + 1])[i], zs[k + 1])))
            for i in (0, 1)
        ]
        for k in range(top)
    ]
    back = [
        edge(V[0][i], V[top][i], line((*P(zs[0])[i], zs[0]), (*P(zs[top])[i], zs[top])))
        for i in (2, 3)
    ]
    F.append(
        face(
            [oe(e, False) for e in [cap[top][2], cap[top][1], cap[top][0], rim[top]]],
            plane((0, 0, zs[top]), (0, 0, 1), (1, 0, 0)),
        )
    )
    F.append(
        face([oe(e, True) for e in [rim[0], *cap[0]]], plane((0, 0, 0), (0, 0, -1), (1, 0, 0)))
    )
    for k in range(top):
        F.append(
            face(
                [oe(rim[k], False), oe(up[k][0], True), oe(rim[k + 1], True), oe(up[k][1], False)],
                bsurf([[(x, y, z) for x, y in C(z)] for z in (zs[k], zs[k + 1])], W),
            )
        )
    F.append(
        face(
            [
                oe(cap[0][0], False),
                *[oe(up[k][1], True) for k in range(top)],
                oe(cap[top][0], True),
                oe(back[0], False),
            ],
            plane((1, 0, 0), (1, 0, 0), (0, 0, 1)),
        )
    )
    F.append(
        face(
            [oe(cap[0][1], False), oe(back[0], True), oe(cap[top][1], True), oe(back[1], False)],
            plane((0, -9, 0), (0, -1, 0), (0, 0, 1)),
        )
    )
    F.append(
        face(
            [
                oe(cap[0][2], False),
                oe(back[1], True),
                oe(cap[top][2], True),
                *[oe(up[k][0], False) for k in reversed(range(top))],
            ],
            plane((-1, 0, 0), (-1, 0, 0), (0, 0, 1)),
        )
    )
else:  # closed: a star-shaped loop, one vertex a rim, a straight seam; run clockwise from +z as the wall wants
    N = R.randint(8, 14)
    ang = [-2 * math.pi * (i + (R.uniform(-0.2, 0.2))) / N for i in range(N)]
    rad = [1 + R.uniform(-amp, amp) for _ in range(N)]
    q = [(r * math.cos(a), r * math.sin(a)) for r, a in zip(rad, ang, strict=True)]
    s = ((q[0][0] + q[-1][0]) / 2, (q[0][1] + q[-1][1]) / 2)
    c = [s, *q, s]
    V = [vtx((*s, z)) for z in (0.0, 1.0)]
    rim = [edge(V[k], V[k], bcurve(nudge(c, float(k)))) for k in (0, 1)]
    seam = edge(V[0], V[1], line((*s, 0.0), (*s, 1.0)))
    F.append(face([oe(rim[1], False)], plane((0, 0, 1), (0, 0, 1), (1, 0, 0))))
    F.append(face([oe(rim[0], True)], plane((0, 0, 0), (0, 0, -1), (1, 0, 0))))
    F.append(
        face(
            [oe(rim[0], False), oe(seam, True), oe(rim[1], True), oe(seam, False)],
            bsurf([[(*p, z) for p in c] for z in (0.0, 1.0)]),
        )
    )
E("MANIFOLD_SOLID_BREP('g', %s)" % E("CLOSED_SHELL('', (%s))" % ", ".join(F)))
src = open(BASE).read()
tail = src[src.index("#84 =") :]
off = len(L) - 83
tail = re.sub(r"#(\d+)", lambda m: "#%d" % (int(m[1]) + off), tail)
tail = re.sub(r"LENGTH_MEASURE\([^)]*\)", "LENGTH_MEASURE(%s)" % ("%.1E" % eps), tail)
print(
    src.split("#1 =")[0] + "".join("#%d = %s;\n" % (i + 1, s) for i, s in enumerate(L)) + tail,
    end="",
)
