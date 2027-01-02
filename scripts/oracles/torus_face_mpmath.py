#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s torus face rows.

Reads the JSON lines that `a_torus_face_reads_no_datum_at_a_lever.rs`'s
`dump_for_the_torus_oracle` and `a_torus_face_reads_its_strip.rs`'s
`dump_for_the_torus_strip_oracle` write, one record per line: the stored torus
(`c` its centre, `k` its axis, `R` and `r` its radii), its loops as edges in
traversal order (each circle's stored centre, axis, first axis and radius, its
span `t0..t1` and traversal, its vertices' stored points, and the apex it ends
at on a spindle sheet), the point `about` that its flux is read about, where it
has one the face's anchor (`lever` and `offset`, `a = lever + offset` read
exactly), and the code's `f64` and interval readings.

The reference is the definition (`[geom-brep.face-anchored.strip]`) integrated
over the stored boundary: each stored circle over its span, joined to its
vertices' stored points by straight segments, or to the next circle where the
loop states no vertices. A boundary point `x` at `rho`
from the axis and `z` along it from the centre, `D` from the core circle, has
its foot at the tube angle `v = atan2(z, rho - R)` and at its own azimuth `u`.
With

    G(v) = r (R v + r sin v),
    P(v) = r ((R^2 + r^2) sin v + R r sin v cos v / 2 + 3/2 R r v),
    Q    = R sin v (R (D - r) + cos v (D^2 - r^2) / 2),

the torus inside the feet has the area `-oint G du` and the flux `-oint P du`
about the centre, and the strip from the feet to the boundary the flux
`-oint Q du` about it, which is exact: the strip's segments run along the
tube's normal. The flux about a point `p` is that, and `(c - p).A` with `A` the
boundary's vector area. Every integral is a quadrature over the boundary's own
parameter. The kernel reads none of this: it sums closed forms about a point of
the face, to the first order in the stand-off, and no centre.

At a sheet's apex `G`, `P` and `Q` are read less their values there, which
closes the loop along the apex's level whatever azimuth it passes the axis at.

It prints, per record, the references in `repr` form (the rows' constants) and
the readings' errors and interval widths against them, relative to the area,
and exits non-zero if an interval misses its reference. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(dump_for_the_torus)' --no-capture \\
        | sed -n 's/^.*TORDUMP //p' > /tmp/torus.jsonl
    python3 scripts/oracles/torus_face_mpmath.py /tmp/torus.jsonl
"""

import json
import sys
from itertools import pairwise

from mpmath import acos, atan2, cos, mp, mpf, nint, pi, sin, sqrt
from mpmath.calculus.quadrature import GaussLegendre

mp.dps = 50
# The 48-point Gauss rule on [-1, 1].
RULE = GaussLegendre(mp).calc_nodes(5, mp.prec + 20)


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


def arc(e):
    """An edge's circle from 0 to 1 in its traversal, and its derivative."""
    c, n, x, rad = vec(e["c"]), vec(e["n"]), vec(e["x"]), mpf(e["rad"])
    y = cross(n, x)
    t0, t1 = mpf(e["t0"]), mpf(e["t1"])
    if not e["forward"]:
        t0, t1 = t1, t0

    def at(s):
        t = t0 + (t1 - t0) * s
        return add(c, scale(add(scale(x, cos(t)), scale(y, sin(t))), rad))

    def rate(s):
        t = t0 + (t1 - t0) * s
        along = sub(scale(y, cos(t)), scale(x, sin(t)))
        return scale(along, rad * (t1 - t0))

    return at, rate, t1 - t0


def segment(a, b):
    """The segment from `a` to `b` from 0 to 1, and its derivative."""
    d = sub(b, a)
    return (lambda s: add(a, scale(d, s))), (lambda _: d)


def breaks(near_start, near_end):
    """Where a path's quadrature is cut: in quarters, and ever finer towards
    an end near the axis, by which its azimuth turns fast."""
    cuts = [mpf(i) / 4 for i in range(5)]
    fine = [mpf(4) ** -i for i in range(2, 45)]
    if near_start:
        cuts += fine
    if near_end:
        cuts += [1 - f for f in fine]
    return sorted(set(cuts))


class Torus:
    def __init__(self, d):
        self.c, self.k = vec(d["c"]), unit(vec(d["k"]))
        self.big, self.r = mpf(d["R"]), mpf(d["r"])

    def forms(self, v, z, rho):
        """`G`, and `P + Q` at the foot level `v` of the point `(rho, z)`."""
        big, r, s, q = self.big, self.r, sin(v), cos(v)
        out = rho - big
        far = sqrt(out * out + z * z)
        g = r * (big * v + r * s)
        p = r * ((big**2 + r**2) * s + big * r * s * q / 2 + 3 * big * r * v / 2)
        strip = big * s * (big * (far - r) + q * (far**2 - r**2) / 2)
        return g, p + strip

    def read(self, x):
        """The height and distance from the axis of a point, and its offset
        across the axis."""
        w = sub(x, self.c)
        z = dot(w, self.k)
        out = sub(w, scale(self.k, z))
        return z, sqrt(dot(out, out)), out


def integrate(d):
    """The face's signed area, its flux about the centre and its boundary's
    vector area."""
    t = Torus(d)
    total = [mpf(0)] * 5
    for lp in d["loops"]:
        # The loop's chart walk starts at its first edge's start.
        apexes = [e["apex"] for e in lp if e.get("apex") is not None]
        base = (mpf(0), mpf(0))
        if apexes:
            top = acos(-t.big / t.r) * (1 if apexes[0] > 0 else -1)
            base = t.forms(top, t.r * sin(top), mpf(0))
        level = None
        for e, after in zip(lp, lp[1:] + lp[:1], strict=True):
            at, rate, turn = arc(e)
            # How fast the edge climbs the tube: a meridian's whole span, a
            # rim's nothing.
            n = unit(vec(e["n"]))
            climb = mpf(0)
            if abs(dot(n, t.k)) < 0.5:
                _, _, out = t.read(at(mpf(1) / 2))
                climb = turn if dot(n, cross(out, t.k)) > 0 else -turn
            paths = [(at, rate, climb)]
            if e["ends"]:
                v0, v1 = vec(e["ends"][0]), vec(e["ends"][1])
                paths = [
                    (*segment(v0, at(mpf(0))), mpf(0)),
                    paths[0],
                    (*segment(at(mpf(1)), v1), mpf(0)),
                ]
            else:
                paths.append((*segment(at(mpf(1)), arc(after)[0](mpf(0))), mpf(0)))
            for x_of, dx_of, rise in paths:
                ends = [t.read(x_of(s)) for s in (mpf(0), mpf(1))]
                if level is None:
                    level = atan2(ends[0][0], ends[0][1] - t.big)
                far = sqrt(dot(dx_of(mpf(1) / 2), dx_of(mpf(1) / 2)))
                cuts = breaks(*(rho < far / 10 for _, rho, _ in ends))
                for lo, hi in pairwise(cuts):
                    half = (hi - lo) / 2
                    for node, weight in RULE:
                        s = (lo + hi) / 2 + half * node
                        x, dx = x_of(s), dx_of(s)
                        z, rho, out = t.read(x)
                        v = atan2(z, rho - t.big)
                        v += 2 * pi * nint((level + rise * s - v) / (2 * pi))
                        du = dot(t.k, cross(out, dx)) / rho**2
                        g, f = t.forms(v, z, rho)
                        va = scale(cross(sub(x, t.c), dx), mpf(1) / 2)
                        row = [(base[0] - g) * du, (base[1] - f) * du, *va]
                        total = [
                            a + half * weight * b
                            for a, b in zip(total, row, strict=True)
                        ]
                level += rise
    return total[0], total[1], total[2:]


def references(d):
    """The record's flux about `about`, its area, and its shape term about its
    anchor where it has one."""
    area, flux, va = integrate(d)
    c = vec(d["c"])

    def about(p):
        return dot(sub(c, p), va) + flux

    shape = None
    if "lever" in d:
        a = [mpf(p) + mpf(q) for p, q in zip(d["lever"], d["offset"], strict=True)]
        shape = about(a)
    return about(vec(d["about"])), abs(area), shape


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: torus_face_mpmath.py DUMP.jsonl")
    missed = []
    with open(sys.argv[1], encoding="utf-8") as dump:
        for line in dump:
            line = line.strip()
            if not line:
                continue
            d = json.loads(line)
            flux, area, shape = references(d)
            read = [("flux", flux), ("area", area)]
            if shape is not None:
                read.append(("shape", shape))
            held, notes = True, []
            for what, want in read:
                lo, hi = (mpf(x) for x in d["i" + what])
                held = held and lo <= want <= hi
                miss = float(abs(mpf(d[what]) - want) / area)
                wide = float((hi - lo) / area)
                notes.append(f"{what} misses {miss:.1e}, {wide:.1e} wide")
            if not held:
                missed.append(d["name"])
            constants = ", ".join(repr(float(want)) for _, want in read)
            print(
                f"{d['name']}: [{constants}]; over the area: {'; '.join(notes)}; "
                f"holds {held}",
                flush=True,
            )
    if missed:
        sys.exit(f"intervals that miss their reference: {missed}")


if __name__ == "__main__":
    main()
