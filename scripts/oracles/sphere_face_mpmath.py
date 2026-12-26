#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s sphere face rows.

Reads the JSON lines `a_sphere_face_reads_no_datum_at_a_lever.rs`'s
`dump_for_the_mpmath_oracle` writes, one face per line: the sense bit
(`along`), the stored sphere (`c` its centre, `R` its radius), its arcs in
loop order (each circle's stored centre `c`, axis `n`, first axis `x` and
radius `rho`, its span `t0..t1`, traversal and the stored points `v0`, `v1`
of its traversal's vertices), the face's anchor (`lever` and `offset`,
`a = lever + offset` read exactly), and the code's `f64` and interval
readings.

It states the real that each of the kernel's two forms reads from the
STORED values (`props::curved::sphere_face`), and picks the form as the
kernel does, by where the boundary reaches from the anchor and never by
the code's answer. With `w = a - c`, `e = w/|w|` and `N` the direction from
`c`, a region near its anchor reads

    shape = R^3 K - (|w| - R) A.e,     area = R^2 K + A.e,
    K = int (1 - e.N) dOmega,

over the region that the boundary's rays bound on the sphere, `A` the
stored boundary's vector area; any other reads `shape = R area - w.A` with
`area` by Gauss-Bonnet. The two are one real on a boundary that lies on
the sphere. Off it they are two, and since each is stated here as the
kernel defines it, this oracle says whether a form is read right and
cannot say which form a face ought to read.

`K` and every solid angle are taken off the boundary by quadrature, as
integrals of `u.(N x dN)` over `1 + u.N`, a form with no singularity but
at `-u`, about whichever axis `u` the boundary keeps farthest from it: the
kernel's closed forms are not used, and `K` is met by the solid angle less
the vector area of the rays' boundary, about two axes.

It prints, per face, the references in `repr` form (the rows' constants)
and the readings' errors and interval widths against them, relative to
the area, and exits non-zero if an interval misses its reference. Run:

    cargo test -p geom-brep --test all -- --ignored --nocapture \\
        a_sphere_face_reads_no_datum_at_a_lever::dump \\
        | sed -n 's/^.*SPHDUMP //p' > /tmp/sph.jsonl
    python3 scripts/oracles/sphere_face_mpmath.py /tmp/sph.jsonl
"""

import json
import sys
from multiprocessing import Pool

from mpmath import atan2, cos, mp, mpf, pi, quad, sin, sqrt

mp.dps = 50


def vec(a):
    return [mpf(x) for x in a]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b, strict=True))


def add(a, b):
    return [x + y for x, y in zip(a, b, strict=True)]


def sub(a, b):
    return [x - y for x, y in zip(a, b, strict=True)]


def scale(a, s):
    return [x * s for x in a]


def cross(a, b):
    return [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]


def unit(a):
    return scale(a, 1 / sqrt(dot(a, a)))


class Arc:
    """A stored arc, its frame squared at 50 digits."""

    def __init__(self, row):
        self.c, self.n = vec(row["c"]), unit(vec(row["n"]))
        x = vec(row["x"])
        self.x = unit(sub(x, scale(self.n, dot(x, self.n))))
        self.y = cross(self.n, self.x)
        self.rho = mpf(row["rho"])
        t0, t1 = mpf(row["t0"]), mpf(row["t1"])
        # The traversal's own start and end parameters.
        self.a, self.b = (t0, t1) if row["forward"] else (t1, t0)
        self.v0, self.v1 = vec(row["v0"]), vec(row["v1"])

    def at(self, t):
        r = add(scale(self.x, cos(t)), scale(self.y, sin(t)))
        return add(self.c, scale(r, self.rho))

    def rate(self, t):
        return scale(sub(scale(self.y, cos(t)), scale(self.x, sin(t))), self.rho)


def boundary(arcs):
    """Every piece of the boundary, `(p(t), p'(t), t0, t1, arc or None)`."""
    out = []
    for arc in arcs:
        start, end = arc.at(arc.a), arc.at(arc.b)
        out.append(chord(arc.v0, start))
        out.append((arc.at, arc.rate, arc.a, arc.b, arc))
        out.append(chord(end, arc.v1))
    return out


def chord(p, q):
    d = sub(q, p)
    return (lambda t: add(p, scale(d, t)), lambda t: d, mpf(0), mpf(1), None)


def vector_area(pieces, lever):
    total = [mpf(0)] * 3
    for p, _, t0, t1, arc in pieces:
        a, b = sub(p(t0), lever), sub(p(t1), lever)
        total = add(total, scale(cross(a, b), mpf(1) / 2))
        if arc is not None:
            span = t1 - t0
            bulge = arc.rho**2 * (span - sin(span)) / 2
            total = add(total, scale(arc.n, bulge))
    return total


def around(pieces, c, u, form):
    """`oint form(z) u.(N x dN)` over the boundary's directions, `z = u.N`."""
    total = mpf(0)
    for p, rate, t0, t1, _ in pieces:
        if t0 == t1 or dot(rate(t0), rate(t0)) == 0:
            continue

        def turn(t, p=p, rate=rate):
            q = sub(p(t), c)
            r2 = dot(q, q)
            # N x N' = q x q' / |q|^2.
            return form(dot(u, q) / sqrt(r2)) * dot(u, cross(q, rate(t))) / r2

        cuts = [t0 + (t1 - t0) * k / 6 for k in range(7)]
        total += quad(turn, cuts, method="gauss-legendre", maxdegree=7)
    return total


def clearest(pieces, c, hints):
    """The axis whose opposite the boundary keeps farthest from."""
    away = [
        unit(sub(p(t0 + (t1 - t0) * i / 24), c))
        for p, _, t0, t1, _ in pieces
        for i in range(25)
    ]
    axes = [scale(h, s) for h in hints for s in (1, -1)]
    return max(axes, key=lambda u: min(dot(u, n) for n in away))


def left_of(pieces, c, hints):
    """The solid angle left of the boundary's rays, in `[0, 4 pi)`."""
    u = clearest(pieces, c, hints)
    return around(pieces, c, u, lambda z: 1 / (1 + z)) % (4 * pi)


def turning(loop, c, radius):
    """A loop's Gauss-Bonnet turning as the kernel reads it: each circle's
    plane over the stored radius."""
    total = mpf(0)
    for i, arc in enumerate(loop):
        total += dot(sub(arc.at(arc.a), c), arc.n) / radius * (arc.b - arc.a)
        after = loop[(i + 1) % len(loop)]
        way = 1 if arc.b > arc.a else -1
        arrive = unit(scale(arc.rate(arc.b), way))
        depart = unit(scale(after.rate(after.a), 1 if after.b > after.a else -1))
        normal = scale(sub(arc.at(arc.b), c), 1 / radius)
        total += atan2(dot(normal, cross(arrive, depart)), dot(arrive, depart))
    return total


def about_anchor(loops, a, c, radius):
    """Whether the kernel reads the boundary about its anchor `a`
    (`SphereShape::about_anchor`)."""
    reach = mpf(0)
    for arc in (arc for loop in loops for arc in loop):
        third = (arc.b - arc.a) / 3
        for i in range(4):
            q = sub(arc.at(arc.a + third * i), a)
            reach = max(reach, sqrt(dot(q, q)) + arc.rho * abs(third) / 2)
    w = sub(a, c)
    offset = abs(sqrt(dot(w, w)) - radius)
    return (reach + offset) / radius <= 1


def curvature(loops, a, c):
    """`K` of the region its loops run about, signed by their traversal."""
    pieces = [piece for loop in loops for piece in boundary(loop)]
    e = unit(sub(a, c))
    k = around(pieces, c, e, lambda z: (1 - z) / (1 + z) / 2)
    # Met by the solid angle about another axis, less the rays' own
    # vector area.
    hints = [arc.n for loop in loops for arc in loop]
    across = around(pieces, c, clearest(pieces, c, hints), lambda z: 1 / (1 + z))
    other = across - around(pieces, c, e, lambda z: mpf(1) / 2)
    turns = (k - other) / (4 * pi)
    assert abs(turns - round(turns)) < mpf(10) ** -40, (k, other)
    return k


def region(loop, c, radius, left):
    """The area on one side of a loop, about the loop's own anchor where it
    lies about it (`loop_areas`)."""
    pieces = boundary(loop)
    points = []
    for arc in loop:
        if arc.v0 not in points:
            points.append(arc.v0)
    a = scale([sum(x) for x in zip(*points, strict=True)], mpf(1) / len(points))
    e = unit(sub(a, c))
    omega = left_of(pieces, c, [e] + [arc.n for arc in loop])
    omega = omega if left else 4 * pi - omega
    if about_anchor([loop], a, c, radius):
        own = radius**2 * curvature([loop], a, c) + dot(vector_area(pieces, a), e)
        spheres = 1 if omega > 2 * pi else 0
        return (own if left else -own) + spheres * 4 * pi * radius**2
    bonnet = 2 * pi - (1 if left else -1) * turning(loop, c, radius)
    # The fan reads the rays' own solid angle, and gives way to
    # Gauss-Bonnet's where the two stand apart.
    apart = abs(omega - bonnet)
    assert apart < mpf(10) ** -12 or apart > 2 * mpf(10) ** -12, apart
    return radius**2 * (omega if omega <= 1 and apart < mpf(10) ** -12 else bonnet)


def refer(row):
    c, radius = vec(row["c"]), mpf(row["R"])
    a = add(vec(row["lever"]), vec(row["offset"]))
    arcs = iter([Arc(r) for r in row["arcs"]])
    loops = [[next(arcs) for _ in range(n)] for n in row["loops"]]
    left = row["along"]
    area = region(loops[0], c, radius, left)
    for ring in loops[1:]:
        area -= region(ring, c, radius, not left)
    va = vector_area([piece for loop in loops for piece in boundary(loop)], a)
    w = sub(a, c)
    if about_anchor(loops, a, c, radius) and area <= 2 * pi * radius**2:
        k = curvature(loops, a, c)
        shape = radius**3 * k - (sqrt(dot(w, w)) - radius) * dot(va, unit(w))
    else:
        shape = (1 if left else -1) * radius * area - dot(w, va)
    return shape, dot(a, va) + shape, area


def report(line):
    """One face's lines, and whether an interval missed its reference."""
    row = json.loads(line)
    shape, flux, area = refer(row)
    sense = "" if row["along"] else ", reversed"
    out = [
        f"{row['name']}{sense}",
        f"    [{float(flux)!r}, {float(area)!r}, {float(shape)!r}]",
    ]
    errs = [
        float((mpf(row[key]) - want) / area)
        for key, want in (("shape", shape), ("flux", flux), ("area", area))
    ]
    text = "    shape {:.1e} flux {:.1e} area {:.1e}".format(*errs)
    missed = False
    for key, want in (("iflux", flux), ("iarea", area)):
        lo, hi = (mpf(x) for x in row[key])
        held = lo <= want <= hi
        missed |= not held
        text += f"  {key} {float((hi - lo) / area):.1e}{'' if held else ' MISSED'}"
    out.append(text)
    return "\n".join(out), missed


def main(path):
    with open(path) as lines, Pool() as pool:
        reports = pool.map(report, lines, chunksize=1)
    for text, _ in reports:
        print(text)
    return 1 if any(missed for _, missed in reports) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
