#!/usr/bin/env python3
"""The 60-digit oracle behind `geom-brep`'s cone face rows.

Reads the JSON lines `a_cone_face_reads_no_datum_at_a_lever.rs`'s
`dump_for_the_mpmath_oracle` writes, one record per line: the stored cone
(`apex`, `k`, `slope`, the tangent of its half-angle `alpha`), its loops' stored edges (a line's origin and
direction, a conic's centre, axis, first axis and semi-axes, each with its
span and traversal), the face's anchor (`a = lever + offset`, read
exactly), and the code's `f64` and interval readings.

From the STORED values at 60 digits, with `n` the outward normal and `u`
the azimuth from the anchor's:

    A = -sum oint (v^2 - vr^2)/2 sin(alpha) du,          the signed area
    C = -sum oint (v^2 - vr^2)/2 sin(alpha) cos(u) du,   int cos(u) dA
    VA = sum 1/2 oint (x - lever) x dx,                  the vector area

`v` an edge's slant (its height over `cos alpha`, or its distance from the
axis over `sin alpha` on a cone flatter than 45 degrees; a stored edge
stands off its cone by its rounding, and these are what the code reads),
`vr` the least slant of a rim or an ellipse's end, or 0 where the face holds
the apex (a placed record's rims and rulings part by their rounding, and
the readings are of one closure). The conics are
integrated numerically. The shape term is

    S(a) = (h sin(alpha)) A - rho cos(alpha) C,

which is `int (x - a).n dA` as it stands (`h`, `rho` the anchor's height
and distance from the axis), read with none of the code's arrangement; and
the flux about the world origin is `a.VA + S(a)`.

It prints, per record, the references in `repr` form (the rows' constants)
and the readings' errors and interval widths, relative to the area. An
interval must hold its own reading's reference, `S` with its last term read
off the stored edges' own vector area as the code reads it, and the script
exits non-zero if one does not. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(a_cone_face) & test(dump_for_the_mpmath_oracle)' --no-capture \\
        | sed -n 's/^.*CONEDUMP //p' > /tmp/cone.jsonl
    python3 scripts/oracles/cone_face_mpmath.py /tmp/cone.jsonl
"""

import json
import sys

from mpmath import atan2, cos, mp, mpf, quad, sin, sqrt

mp.dps = 60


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


def square(x, k):
    return unit(sub(x, scale(k, dot(x, k))))


class Edge:
    """A stored edge: its point and derivative at a parameter."""

    def __init__(self, d):
        self.line = d["kind"] == "line"
        self.o = vec(d["o"])
        self.t0, self.t1 = mpf(d["t0"]), mpf(d["t1"])
        self.sign = 1 if d["forward"] else -1
        if self.line:
            self.dir = unit(vec(d["dir"]))
        else:
            self.k = unit(vec(d["k"]))
            x = square(vec(d["x"]), self.k)
            self.a, self.b = mpf(d["a"]), mpf(d["b"])
            self.x, self.y = scale(x, self.a), scale(cross(self.k, x), self.b)
            self.rim = self.a == self.b

    def at(self, t):
        if self.line:
            return add(self.o, scale(self.dir, t))
        return add(self.o, add(scale(self.x, cos(t)), scale(self.y, sin(t))))

    def rate(self, t):
        return add(scale(self.x, -sin(t)), scale(self.y, cos(t)))

    def vector_area(self, about):
        """`1/2 int (x - about) x dx` along the stored traversal."""
        p, q = sub(self.at(self.t0), about), sub(self.at(self.t1), about)
        out = cross(p, q)
        if not self.line:
            span = self.t1 - self.t0
            out = add(out, scale(self.k, self.a * self.b * (span - sin(span))))
        return scale(out, mpf(self.sign) / 2)


def references(d):
    """Flux, area and shape at 60 digits, and the shape as the code's own
    arrangement reads the stored record."""
    apex, axis, slope = vec(d["apex"]), unit(vec(d["k"])), mpf(d["slope"])
    ca = 1 / sqrt(1 + slope * slope)
    sa = slope * ca
    lever, offset = vec(d["lever"]), vec(d["offset"])
    a = add(lever, offset)
    from_apex = sub(a, apex)
    h = dot(from_apex, axis)
    k = axis if h > 0 else scale(axis, -1)
    h = abs(h)
    radial = sub(from_apex, scale(k, h))
    rho = sqrt(dot(radial, radial))
    e = unit(radial) if rho > mpf(10) ** -30 else unit(square([mpf(1), mpf(0), mpf(0)], k))
    t = cross(k, e)
    steep = sa <= ca
    edges = [Edge(e_) for lp in d["loops"] for e_ in lp]

    def slant(edge, s):
        if edge.rim:
            return dot(sub(edge.o, apex), k) / ca if steep else edge.a / sa
        w = sub(edge.at(s), apex)
        along = dot(w, k)
        return along / ca if steep else sqrt(dot(w, w) - along * along) / sa

    ref = 0 if "Apex" in d["name"] else min(
        slant(edge, s) for edge in edges if not edge.line for s in (edge.t0, edge.t1)
    )
    area = cosine = mpf(0)
    va = [mpf(0)] * 3
    for edge in edges:
        va = add(va, edge.vector_area(lever))
        if edge.line:
            continue
        if edge.rim:
            v = slant(edge, edge.t0)
            turn = edge.sign * (edge.t1 - edge.t0) * (1 if dot(edge.k, k) > 0 else -1)
            ends = [sub(edge.at(s), edge.o) for s in (edge.t0, edge.t1)]
            sines = [atan2(dot(p, t), dot(p, e)) for p in ends]
            level = (v * v - ref * ref) / 2 * sa
            area -= level * turn
            cosine -= level * edge.sign * (sin(sines[1]) - sin(sines[0]))
            continue

        def read(s, with_cos, edge=edge):
            w = sub(edge.at(s), apex)
            xi, eta = dot(w, e), dot(w, t)
            r2 = xi * xi + eta * eta
            v = slant(edge, s)
            p = edge.rate(s)
            rate = (xi * dot(p, t) - eta * dot(p, e)) / r2
            out = (v * v - ref * ref) / 2 * sa * rate
            return out * xi / sqrt(r2) if with_cos else out

        cuts = [edge.t0 + (edge.t1 - edge.t0) * mpf(i) / 6 for i in range(7)]
        area -= edge.sign * quad(lambda s: read(s, False), cuts)
        cosine -= edge.sign * quad(lambda s: read(s, True), cuts)
    shape = h * sa * area - rho * ca * cosine
    stands = rho * ca - h * sa
    if 2 * rho * ca <= h * sa:
        coded = h * sa * area - dot(radial, va)
    else:
        normal = sub(scale(e, ca), scale(k, sa))
        coded = (rho - stands * ca) * ca * (area - cosine) - stands * dot(va, normal)
    lever_term = dot(a, va)
    return lever_term, area, shape, coded


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: cone_face_mpmath.py DUMP.jsonl")
    missed = []
    with open(sys.argv[1], encoding="utf-8") as dump:
        for line in dump:
            if not line.strip():
                continue
            d = json.loads(line)
            lever_term, area, shape, coded = references(d)
            size = abs(area)
            flux = lever_term + coded
            (lo, hi), (alo, ahi) = map(vec, (d["iflux"], d["iarea"]))
            held = lo <= flux <= hi and alo <= size <= ahi
            label = f"{d['case']}{' placed' if d['placed'] else ''}"
            if not held:
                missed.append(label)
            print(
                f"{label:9} [{float(lever_term + shape)!r}, {float(size)!r}, {float(shape)!r}] "
                f"misses/A: shape {float(abs(mpf(d['shape']) - shape) / size):.1e} "
                f"flux {float(abs(mpf(d['flux']) - lever_term - shape) / size):.1e} "
                f"area {float(abs(mpf(d['area']) - size) / size):.1e}; "
                f"record {float(abs(coded - shape) / size):.1e}; "
                f"widths/A: flux {float((hi - lo) / size):.1e} "
                f"area {float((ahi - alo) / size):.1e}, holds {held}"
            )
    if missed:
        sys.exit(f"intervals that miss their reference: {missed}")


if __name__ == "__main__":
    main()
