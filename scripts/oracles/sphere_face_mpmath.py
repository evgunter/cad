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

It states the real that a face off its sphere is
(`[geom-brep.face-anchored.strip]`), from the STORED values: the sphere
inside its boundary's feet, which are where the boundary's rays from the
centre `c` meet it, and the strip of segments from each foot to its boundary
point. A strip along those rays has no flux about `c`, so with `w = a - c`
and `A` the stored boundary's vector area

    area = R^2 Omega,     shape = (sign) R area - w.A,

`Omega` the solid angle of the rays' region and `sign` the sense bit's. The
strip is integrated too, as the surface it is, and its flux about the anchor
met with what this leaves for it.

Every solid angle is taken off the boundary by quadrature, as the
integral of `u.(N x dN)` over `1 + u.N`, a form with no singularity but
at `-u`, about the axis `u` that the boundary keeps farthest from it, and
again about another: the kernel's closed forms are not used.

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

from mpmath import cos, mp, mpf, pi, quad, sin, sqrt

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


def solid(loop, c, left):
    """The solid angle on one side of a loop's rays, in `(0, 4 pi)`, had about
    two axes."""
    pieces = boundary(loop)
    points = [arc.v0 for arc in loop]
    middle = scale([sum(x) for x in zip(*points, strict=True)], mpf(1) / len(points))
    hints = [arc.n for arc in loop]
    off = sub(middle, c)
    if dot(off, off) > mpf(10) ** -12 * dot(sub(points[0], c), sub(points[0], c)):
        hints.append(unit(off))
    u = clearest(pieces, c, hints)
    other = unit(add(u, scale(perpendicular(u), mpf(1) / 7)))
    omega, met = (around(pieces, c, v, lambda z: 1 / (1 + z)) for v in (u, other))
    turns = (omega - met) / (4 * pi)
    assert abs(turns - round(turns)) < mpf(10) ** -35, (omega, met)
    return (omega if left else -omega) % (4 * pi)


def perpendicular(u):
    least = min(range(3), key=lambda i: abs(u[i]))
    return unit(cross(u, [mpf(int(i == least)) for i in range(3)]))


def strip_flux(pieces, c, radius, a):
    """The strip's flux about `a`, as the ruled surface `y = f + s (p - f)`
    from each foot `f`, `0 <= s <= 1`: its integrand is a cubic in `s` at
    most, which Simpson's rule holds."""
    total = mpf(0)
    for p, rate, t0, t1, _ in pieces:
        if t0 == t1 or dot(rate(t0), rate(t0)) == 0:
            continue

        def across(t, p=p, rate=rate):
            q, dq = sub(p(t), c), rate(t)
            r = sqrt(dot(q, q))
            foot = scale(q, radius / r)
            # The foot's rate: the point's own across its ray, over `r/R`.
            dfoot = scale(sub(dq, scale(q, dot(q, dq) / r**2)), radius / r)
            rule = sub(q, foot)
            out = mpf(0)
            for s, weight in ((mpf(0), 1), (mpf(1) / 2, 4), (mpf(1), 1)):
                y = add(foot, scale(rule, s))
                dy = add(dfoot, scale(sub(dq, dfoot), s))
                # Left of the traversal inside the boundary: along the
                # boundary, then in to the foot.
                normal = cross(rule, dy)
                out += weight * dot(sub(add(c, y), a), normal)
            return out / 6

        cuts = [t0 + (t1 - t0) * k / 6 for k in range(7)]
        total += quad(across, cuts, method="gauss-legendre", maxdegree=7)
    return total


def refer(row):
    c, radius = vec(row["c"]), mpf(row["R"])
    a = add(vec(row["lever"]), vec(row["offset"]))
    arcs = iter([Arc(r) for r in row["arcs"]])
    loops = [[next(arcs) for _ in range(n)] for n in row["loops"]]
    left = row["along"]
    omega = solid(loops[0], c, left)
    for ring in loops[1:]:
        omega -= solid(ring, c, not left)
    area = radius**2 * omega
    pieces = [piece for loop in loops for piece in boundary(loop)]
    va = vector_area(pieces, a)
    w = sub(a, c)
    signed = radius * area if left else -radius * area
    shape = signed - dot(w, va)
    # The region's vector area on the sphere, and the strip's own flux.
    feet = [around(pieces, c, axis(i), lambda z: mpf(1) / 2) for i in range(3)]
    within = signed - radius**2 * dot(w, feet)
    strip = strip_flux(pieces, c, radius, a)
    assert abs(within + strip - shape) < mpf(10) ** -30 * max(abs(signed), 1)
    return shape, dot(a, va) + shape, area


def axis(i):
    return [mpf(int(i == j)) for j in range(3)]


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
