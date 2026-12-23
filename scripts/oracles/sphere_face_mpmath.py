#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s sphere face rows.

Reads the JSON lines `a_sphere_face_reads_no_datum_at_a_lever.rs`'s
`dump_for_the_mpmath_oracle` writes, one face per line: the stored sphere
(`c` its centre, `R` its radius), its arcs in loop order (each circle's
stored centre `c`, axis `n`, first axis `x` and radius `rho`, its span
`t0..t1`, traversal and the stored points `v0`, `v1` of its traversal's
vertices), the face's anchor (`lever` and `offset`, `a = lever + offset`
read exactly), and the code's `f64` and interval readings.

With `w = a - c`, `e = w/|w|` and `N` the direction from `c`, the face's
readings are, from the STORED values,

    shape = R^3 K - (|w| - R) A.e,     area = R^2 K + A.e,
    flux  = a.A + shape,               K = int (1 - e.N) dOmega,

`A` its boundary's vector area, each arc its circle's and each gap to a
vertex a straight segment. A face too wide to be read about its anchor
(`near` false) reads its solid angle `W` instead, `shape = R^3 W - w.A`
and `area = R^2 W`: the same numbers on a boundary that lies on the
sphere, apart by the area times its distance from it otherwise. `K` is taken off the boundary by quadrature, as
the integral of `(1 - z)/(1 + z)/2 * e.(N x dN)`, `z = e.N`, over the
boundary's directions, a form with no singularity but at `-e`: the
kernel's own closed form is not used. A face whose boundary comes within
half a radian of `-e` (a belt, a wide cap) reads its solid angle as a fan
of geodesic triangles and circle segments instead, which the quadrature
is checked against on every other face.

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

from mpmath import atan2, cos, mp, mpf, nint, pi, quad, sin, sqrt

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


def curvature(pieces, c, e):
    """`K` by quadrature over the boundary's directions."""
    total = mpf(0)
    for p, rate, t0, t1, _ in pieces:

        def form(t, p=p, rate=rate):
            q = sub(p(t), c)
            r2 = dot(q, q)
            z = dot(e, q) / sqrt(r2)
            # N x N' = q x q' / |q|^2.
            turn = dot(e, cross(q, rate(t))) / r2
            return (1 - z) / (1 + z) / 2 * turn

        cuts = [t0 + (t1 - t0) * k / 6 for k in range(7)]
        total += quad(form, cuts, method="gauss-legendre", maxdegree=7)
    return total


def triangle(q, a, b):
    q, a, b = unit(q), unit(a), unit(b)
    across = 1 + dot(q, a) + dot(q, b) + dot(a, b)
    return 2 * atan2(dot(q, cross(a, b)), across)


def fan(pieces, c, e):
    """The solid angle left of the boundary, modulo `4 pi`, about `e`."""
    total = mpf(0)
    for p, _, t0, t1, arc in pieces:
        n = 1 if arc is None else 3
        ts = [t0 + (t1 - t0) * k / n for k in range(n + 1)]
        for s, t in zip(ts, ts[1:], strict=False):
            a, b = sub(p(s), c), sub(p(t), c)
            total += triangle(e, a, b)
            if arc is not None:
                h = dot(sub(arc.c, c), arc.n)
                h /= sqrt(h**2 + arc.rho**2)
                total += (t - s) * (1 - h) - triangle(arc.n, a, b)
    return total


def near(pieces, a, offset, radius, solid):
    """Whether the kernel reads the face about its anchor
    (`SphereShape::near`)."""
    reach = mpf(0)
    for p, _, t0, t1, arc in pieces:
        if arc is None:
            continue
        third = (t1 - t0) / 3
        for i in range(4):
            q = sub(p(t0 + third * i), a)
            run = arc.rho * abs(third) / 2
            reach = max(reach, sqrt(dot(q, q)) + run)
    return (reach + abs(offset)) / radius <= 1 and solid <= 2 * pi


def refer(row):
    c, radius = vec(row["c"]), mpf(row["R"])
    a = add(vec(row["lever"]), vec(row["offset"]))
    pieces = boundary([Arc(r) for r in row["arcs"]])
    va = vector_area(pieces, a)
    w = sub(a, c)
    e = unit(w)
    offset = sqrt(dot(w, w)) - radius
    ideal = dot(va, e) / radius**2
    solid = fan(pieces, c, e)
    # The branch: the reading nearest the code's own area.
    turns = nint((mpf(row["area"]) / radius**2 - solid) / (4 * pi))
    solid += 4 * pi * turns
    k = solid - ideal
    nearest = min(
        dot(e, unit(sub(p(t0 + (t1 - t0) * i / 24), c)))
        for p, _, t0, t1, _ in pieces
        for i in range(25)
    )
    if turns == 0 and nearest > cos(pi - mpf(1) / 2):
        by_quad = curvature(pieces, c, e)
        # The fan takes each circle's centre on its axis, which its record
        # leaves by the rounding of its coordinates: apart by that times
        # the face's extent.
        slack = mpf(10) ** -15 * (1 + sqrt(dot(c, c)) / radius)
        assert abs(by_quad - k) <= slack * sqrt(abs(ideal)), row["name"]
        k = by_quad
    along = dot(va, e)
    if near(pieces, a, offset, radius, solid):
        shape = radius**3 * k - offset * along
        area = radius**2 * k + along
    else:
        shape = radius**3 * solid - dot(w, va)
        area = radius**2 * solid
    return shape, dot(a, va) + shape, area


def main(path):
    missed = False
    with open(path) as lines:
        for line in lines:
            row = json.loads(line)
            shape, flux, area = refer(row)
            name = row["name"]
            print(f"{name}\n    [{float(flux)!r}, {float(area)!r}, {float(shape)!r}]")
            errs = [
                float((mpf(row[key]) - want) / area)
                for key, want in (("shape", shape), ("flux", flux), ("area", area))
            ]
            print("    shape {:.1e} flux {:.1e} area {:.1e}".format(*errs), end="")
            if "iflux" not in row:
                print()
                continue
            for key, want in (("iflux", flux), ("iarea", area)):
                lo, hi = (mpf(x) for x in row[key])
                held = lo <= want <= hi
                missed |= not held
                width = float((hi - lo) / area)
                print(f"  {key} {width:.1e}{'' if held else ' MISSED'}", end="")
            print()
    return 1 if missed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
