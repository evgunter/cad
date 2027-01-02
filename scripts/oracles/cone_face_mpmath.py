#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s cone face rows.

Reads the JSON lines `a_cone_face_reads_no_datum_at_a_lever.rs`'s
`dump_for_the_mpmath_oracle` writes, one record per line: the stored cone
(`apex`, `k`, `slope`, the tangent of its half-angle), its loops' stored edges
(a line's origin and direction, a conic's centre, axis, first axis and
semi-axes, each with its span and traversal), the face's anchor
(`a = lever + offset`, read exactly), and the code's `f64` and interval
readings.

The references are `cone_strip_mpmath.py`'s, the definition of
`[geom-brep.face-anchored.strip]` over the STORED values: the face is its cone out
to its boundary's feet and the strip that joins the two, since a placed
record's rims and rulings part from its cone, and from each other, by their
rounding. The shape term is the face's flux about its anchor.

It prints, per record, the references in `repr` form (the rows' constants)
and the readings' errors and interval widths, relative to the area, and exits
non-zero if an interval misses its reference. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(a_cone_face) & test(dump_for_the_mpmath_oracle)' --no-capture \\
        | sed -n 's/^.*CONEDUMP //p' > /tmp/cone.jsonl
    python3 scripts/oracles/cone_face_mpmath.py /tmp/cone.jsonl
"""

import json
import sys

from cone_strip_mpmath import measured
from mpmath import cos, mp, mpf, sin, sqrt
from plane_face_mpmath import cross, dot, plus, scaled, segment, vec

mp.dps = 50


def unit(a):
    return scaled(a, 1 / sqrt(dot(a, a)))


def traversed(edge):
    """A stored edge: its point and derivative at a parameter, and its breaks in
    its traversal."""
    o, t0, t1 = vec(edge["o"]), mpf(edge["t0"]), mpf(edge["t1"])
    straight = edge["kind"] == "line"
    if straight:
        d = unit(vec(edge["dir"]))
        cuts = [t0, t1]

        def at(t):
            return plus(o, d, t), d

    else:
        k, x = unit(vec(edge["k"])), vec(edge["x"])
        x = unit(plus(x, k, -dot(x, k)))
        y = cross(k, x)
        a, b = mpf(edge["a"]), mpf(edge["b"])
        cuts = [t0 + (t1 - t0) * i / 6 for i in range(7)]

        def at(t):
            return (
                plus(plus(o, x, a * cos(t)), y, b * sin(t)),
                plus(scaled(x, -a * sin(t)), y, b * cos(t)),
            )

    return at, cuts if edge["forward"] else cuts[::-1], straight


def boundary(loops):
    """Every edge, and the chord that joins each one's end to the next's start."""
    for loop in loops:
        edges = [traversed(e) for e in loop]
        for i, (at, cuts, straight) in enumerate(edges):
            after, starts, _ = edges[(i + 1) % len(edges)]
            yield at, cuts, straight
            yield (*segment(at(cuts[-1])[0], after(starts[0])[0]), True)


def references(d):
    """Flux, area and shape term at 50 digits."""
    apex, axis = vec(d["apex"]), unit(vec(d["k"]))
    anchor = plus(vec(d["lever"]), vec(d["offset"]))
    k = axis if dot(plus(anchor, apex, -1), axis) > 0 else scaled(axis, -1)
    cone = (apex, k, mpf(d["slope"]))
    edges = list(boundary(d["loops"]))
    flux, area = measured(edges, cone, [mpf(0)] * 3)
    shape, _ = measured(edges, cone, anchor)
    return flux, area, shape


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: cone_face_mpmath.py DUMP.jsonl")
    missed = []
    with open(sys.argv[1], encoding="utf-8") as dump:
        for line in filter(None, map(str.strip, dump)):
            d = json.loads(line)
            flux, area, shape = references(d)
            size = abs(area)
            (lo, hi), (alo, ahi) = map(vec, (d["iflux"], d["iarea"]))
            held = lo <= flux <= hi and alo <= size <= ahi
            label = f"{d['case']}{' placed' if d['placed'] else ''}"
            if not held:
                missed.append(label)
            print(
                f"{label:9} [{float(flux)!r}, {float(size)!r}, {float(shape)!r}] "
                f"misses/A: shape {float(abs(mpf(d['shape']) - shape) / size):.1e} "
                f"flux {float(abs(mpf(d['flux']) - flux) / size):.1e} "
                f"area {float(abs(mpf(d['area']) - size) / size):.1e}; "
                f"widths/A: flux {float((hi - lo) / size):.1e} "
                f"area {float((ahi - alo) / size):.1e}, holds {held}"
            )
    if missed:
        sys.exit(f"intervals that miss their reference: {missed}")


if __name__ == "__main__":
    main()
