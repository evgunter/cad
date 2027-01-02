#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s rows of a cone face's strip.

Reads the JSON lines `a_cone_face_reads_its_strip.rs`'s
`dump_for_the_cone_strip_oracle` writes, one record per line: the stored cone
(`held`, its point, `axis`, the `radius` of its circle there, zero where that
point is the apex, and `slope`, its half angle's tangent), the loops as edges in
traversal order (each carrier's stored values, its span and traversal, and its
vertices' stored points), and the code's `f64` and interval readings.

The reference is the definition of `[geom-brep.face-anchored.strip]`. Taken from
the apex, a boundary point at the azimuth `u` is `v g(u) + w n(u)`, `g` the
generator and `n` the cone's normal, and its foot is `v g`, or the apex where `v`
is negative. The part of the cone inside the feet has the area
`-oint v^2 sin(alpha)/2 du`, and its flux about `c`, `C` from the apex, is the same
with `-C.n(u)` beside it, since the cone has none about its apex. The strip is the
ruled surface `v g + s n`, `0 <= s <= w`, whose flux about `c` is the double
integral of `(x - c).(n x dx)` over it, taken over `s` by a rule exact for its
degree; from the apex it is the cone over the boundary there. Each is a quadrature
over each edge's parameter of its carrier evaluated from the stored values, a
segment on each side joining the carrier's end to its vertex. The kernel reads the
strip by other forms, about the face's own anchor, and its closed forms to the
first order, so the two share no step past the definition.

It prints, per record, the references in `repr` form (the rows' constants) and
the readings' errors and interval widths against them, relative to the area, and
exits non-zero if an interval misses its reference. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(dump_for_the_cone_strip_oracle)' --no-capture \\
        | sed -n 's/^.*CONESTRIP //p' > /tmp/strip.jsonl
    python3 scripts/oracles/cone_strip_mpmath.py /tmp/strip.jsonl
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
        (*segment(start, at(cuts[0])[0]), True),
        (at, cuts, "line" in edge["on"]),
        (*segment(at(cuts[-1])[0], end), True),
    ]


def nearest(at, cuts, apex, k):
    """A straight piece's breaks, and where it passes nearest the axis: its
    azimuth turns there, on a generator that runs to the apex within a width
    that no rule finds."""
    x, d = at(cuts[0])
    x = plus(x, apex, -1)
    x, d = (plus(v, k, -dot(v, k)) for v in (x, d))
    square = dot(d, d)
    if square == 0:
        return cuts
    t = cuts[0] - dot(x, d) / square
    low, high = sorted((cuts[0], cuts[-1]))
    return [cuts[0], t, cuts[-1]] if low < t < high else cuts


def measured(boundary, cone, c):
    """The flux about `c` and the signed area of the face of `cone`, its apex,
    its unit axis into the nappe and its slope, that `boundary` bounds: a piece
    at a time, each its point and derivative, its breaks, and whether it is
    straight."""
    apex, k, slope = cone
    cos_a = 1 / sqrt(1 + slope**2)
    sin_a = slope * cos_a
    lever = plus(c, apex, -1)
    nodes = [
        (mpf(1) / 2 - sqrt(mpf(3) / 5) / 2, mpf(5) / 18),
        (mpf(1) / 2, mpf(8) / 18),
    ]
    nodes.append((1 - nodes[0][0], nodes[0][1]))

    def read(at, t):
        x, dx = at(t)
        x = plus(x, apex, -1)
        z, dz = dot(x, k), dot(dx, k)
        across = plus(x, k, -z)
        rho = sqrt(dot(across, across))
        e = scaled(across, 1 / rho)
        du = dot(k, cross(across, dx)) / rho**2
        v, w = z * cos_a + rho * sin_a, rho * cos_a - z * sin_a
        if v < 0:
            return -dot(lever, cross(x, dx)) / 2, mpf(0)
        dv = dz * cos_a + dot(e, dx) * sin_a
        g = plus(scaled(k, cos_a), e, sin_a)
        n = plus(scaled(e, cos_a), k, -sin_a)
        around = cross(k, e)
        cone = -(v**2) * sin_a / 2 * du
        strip = mpf(0)
        for at_s, weight in nodes:
            s = at_s * w
            point = plus(scaled(g, v), n, s)
            turned = scaled(around, (v * sin_a + s * cos_a) * du)
            facing = cross(n, plus(turned, g, dv))
            strip += weight * w * dot(plus(point, lever, -1), facing)
        return -dot(lever, n) * cone + strip, cone

    flux, area = mpf(0), mpf(0)
    for at, cuts, straight in boundary:
        if straight and at(cuts[0])[0] == at(cuts[-1])[0]:
            continue
        breaks = nearest(at, cuts, apex, k) if straight else cuts
        flux += quad(lambda t, at=at: read(at, t)[0], breaks)
        area += quad(lambda t, at=at: read(at, t)[1], breaks)
    return flux, area


def references(d):
    """The record's flux about the world origin and its area, at 50 digits."""
    axis = vec(d["axis"])
    k = scaled(axis, 1 / sqrt(dot(axis, axis)))
    slope = mpf(d["slope"])
    apex = plus(vec(d["held"]), k, -mpf(d["radius"]) / slope)
    boundary = [p for loop in d["loops"] for edge in loop for p in pieces(edge)]
    return measured(boundary, (apex, k, slope), [mpf(0)] * 3)


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: cone_strip_mpmath.py DUMP.jsonl")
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
