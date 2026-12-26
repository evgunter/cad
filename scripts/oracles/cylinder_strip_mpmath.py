#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s rows of a cylinder face's strip.

Reads the JSON lines `a_cylinder_face_reads_its_strip.rs`'s
`dump_for_the_cylinder_strip_oracle` writes, one record per line: the stored
cylinder (`origin`, `axis`, `radius`), the point `about` the flux is read about,
the loops as edges in traversal order (each carrier's stored values, its span and
traversal, and its vertices' stored points), and the code's `f64` and interval
readings.

The reference is the definition of `[geom-brep.face-anchored.strip]`. In the
record's own frame a boundary point is `(rho, u, z)`, `z` from the face's own
level, and its foot is `(R, u, z)`. The part of the wall inside the feet has the
area `-R oint z du`, and its flux about `c`, whose offset from the axis at that
level is `w`, is `-R oint z (R - w.n(u)) du` less the level's part, `n` the
wall's normal: the wall's density `R - w.n` reads no level. The strip is the ruled
surface `foot + s n`, `0 <= s <= rho - R`, whose flux about `c` is the double
integral of `(x - c).(n x dx)` over it, taken over `s` by a rule exact for its
degree. Each is a quadrature over each edge's parameter of its carrier evaluated
from the stored values, a segment on each side joining the carrier's end to its
vertex. The kernel sums the boundary's vector area about its own corner and reads
the strip in closed form to the first order, so the two share no step past the
definition.

It prints, per record, the references in `repr` form (the rows' constants) and
the readings' errors and interval widths against them, relative to the area, and
exits non-zero if an interval misses its reference. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(dump_for_the_cylinder_strip_oracle)' --no-capture \\
        | sed -n 's/^.*CYLSTRIP //p' > /tmp/strip.jsonl
    python3 scripts/oracles/cylinder_strip_mpmath.py /tmp/strip.jsonl
"""

import json
import sys

from mpmath import mp, mpf, quad, sqrt
from plane_face_mpmath import carrier, cross, dot, plus, scaled, segment, vec

mp.dps = 50


def pieces(edge):
    """An edge as traversed: its carrier between the segments that join it to
    its vertices, each a map to a point and a derivative, and its breaks."""
    t0, t1 = mpf(edge["t0"]), mpf(edge["t1"])
    at, cuts = carrier(edge["on"], t0, t1)
    if not edge["forward"]:
        cuts = cuts[::-1]
    start, end = (vec(p) for p in edge["ends"])
    return [
        segment(start, at(cuts[0])[0]),
        (at, cuts),
        segment(at(cuts[-1])[0], end),
    ]


def references(d):
    """The record's flux about its point and its area, at 50 digits."""
    axis = vec(d["axis"])
    k = scaled(axis, 1 / sqrt(dot(axis, axis)))
    radius, c = mpf(d["radius"]), vec(d["about"])
    origin = vec(d["origin"])
    level = dot(plus(vec(d["loops"][0][0]["ends"][0]), origin, -1), k)
    base = plus(origin, k, level)
    lever = plus(c, base, -1)
    nodes = [
        (mpf(1) / 2 - sqrt(mpf(3) / 5) / 2, mpf(5) / 18),
        (mpf(1) / 2, mpf(8) / 18),
    ]
    nodes.append((1 - nodes[0][0], nodes[0][1]))
    flux, area = mpf(0), mpf(0)
    for loop in d["loops"]:
        for edge in loop:
            for at, cuts in pieces(edge):

                def read(t, at=at):
                    x, dx = at(t)
                    x = plus(x, base, -1)
                    z = dot(x, k)
                    across = plus(x, k, -z)
                    rho = sqrt(dot(across, across))
                    n = scaled(across, 1 / rho)
                    du = dot(k, cross(across, dx)) / rho**2
                    dz = dot(dx, k)
                    around = cross(k, n)
                    wall = -radius * z * (radius - dot(lever, n)) * du
                    strip = mpf(0)
                    for at_s, weight in nodes:
                        s = at_s * (rho - radius)
                        point = plus(scaled(n, radius + s), k, z)
                        along = plus(scaled(around, (radius + s) * du), k, dz)
                        facing = cross(n, along)
                        strip += (
                            weight
                            * (rho - radius)
                            * dot(plus(point, lever, -1), facing)
                        )
                    return wall + strip, -radius * z * du

                flux += quad(lambda t, read=read: read(t)[0], cuts)
                area += quad(lambda t, read=read: read(t)[1], cuts)
    return flux, area


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: cylinder_strip_mpmath.py DUMP.jsonl")
    missed = []
    with open(sys.argv[1], encoding="utf-8") as dump:
        for line in filter(None, map(str.strip, dump)):
            d = json.loads(line)
            flux, area = references(d)
            held = True
            report = []
            for what, want in (("flux", flux), ("area", area)):
                lo, hi = (mpf(x) for x in d["i" + what])
                held = held and lo <= want <= hi
                miss, width = abs(mpf(d[what]) - want) / area, (hi - lo) / area
                report.append(
                    f"{what} miss/A {float(miss):.2e}, width/A {float(width):.2e}"
                )
            if not held:
                missed.append(d["name"])
            print(f"    // {d['name']}\n    [{float(flux)!r}, {float(area)!r}],")
            print(f"{d['name']}: {'; '.join(report)}, holds {held}", file=sys.stderr)
    if missed:
        sys.exit(f"intervals that miss their reference: {missed}")


if __name__ == "__main__":
    main()
