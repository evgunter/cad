#!/usr/bin/env python3
"""The 60-digit oracle behind `geom-brep`'s torus face rows.

Reads the JSON lines `a_torus_face_reads_no_datum_at_a_lever.rs`'s
`dump_for_the_torus_oracle` writes, one record per line: the stored torus
(`c` its centre, `k` its axis, `R` and `r` its radii), its loops as edges in
traversal order (each circle's stored centre, axis, first axis and radius, its
span `t0..t1` and traversal, and its vertices' stored points), the face's anchor (`lever` and `offset`,
`a = lever + offset` read exactly), and the code's `f64` and interval readings.

The reference reads each loop on the torus' chart from its STORED values: a
rim's level is the tube angle of (its radius less `R`, its centre's height), on
the turn the meridians before it reach, and its azimuths are its span's from the
record's first rim's first axis. About a point `p`, with `w = c - p`,

    (x - p).n = R cos v + r + cos v (w.e(u)) + sin v (w.k),
    dA = r (R + r cos v) du dv,

whose integral over the region is minus the loop integral of its primitive in
`v` along `du`, elementary on a rim. That is the form levered from the centre
which the kernel must not read at `f64`; at 60 digits it is exact enough. The
integrand and its primitives share no step with the kernel's. What a record
means does: the chart levels, turns and lift are parsed as the kernel's are, and
the vector area is of the same closed loops.

That integral about the anchor `a` is the shape term `S(a)`. The flux about the
world origin is `a.A + S(a)`, `A` the vector area of the loops as they are
closed (`[geom-brep.face-anchored.closed]`): each stored circle over its span,
joined to its vertices' stored points by straight segments.

It prints, per record, the references in `repr` form (the rows' constants) and
the readings' errors and interval widths against them, relative to the area, and
exits non-zero if an interval misses its reference. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(dump_for_the_torus_oracle)' --no-capture \\
        | sed -n 's/^.*TORDUMP //p' > /tmp/torus.jsonl
    python3 scripts/oracles/torus_face_mpmath.py /tmp/torus.jsonl
"""

import json
import sys

from mpmath import acos, atan2, cos, mp, mpf, nint, pi, sin, sqrt

mp.dps = 60


def vec(a):
    return [mpf(x) for x in a]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b, strict=True))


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


def across(a, k):
    return sub(a, scale(k, dot(a, k)))


def chart(d):
    """Each loop's rims as `(v, u0, u1)`, `v` on the loop's lift."""
    c, k, big = vec(d["c"]), unit(vec(d["k"])), mpf(d["R"])
    first = next(
        e for lp in d["loops"] for e in lp if abs(dot(unit(vec(e["n"])), k)) > 0.5
    )
    x = unit(across(vec(first["x"]), k))
    y = cross(k, x)
    loops = []
    for lp in d["loops"]:
        steps = []
        for e in lp:
            w, n = sub(vec(e["c"]), c), unit(vec(e["n"]))
            t0, t1 = mpf(e["t0"]), mpf(e["t1"])
            if not e["forward"]:
                t0, t1 = t1, t0
            if abs(dot(n, k)) > 0.5:
                turn = 1 if dot(n, k) > 0 else -1
                e_x = vec(e["x"])
                base = atan2(dot(e_x, y), dot(e_x, x))
                level = atan2(dot(w, k), mpf(e["rad"]) - big)
                steps.append(("rim", level, base + turn * t0, base + turn * t1))
            else:
                # A lemon's meridian lies across the axis from its centre.
                out = scale(unit(across(w, k)), 1 if big > 0 else -1)
                turn = 1 if dot(n, cross(out, k)) > 0 else -1
                u = atan2(dot(out, y), dot(out, x))
                steps.append(("meridian", turn * (t1 - t0), u))
        at = next(i for i, s in enumerate(steps) if s[0] == "rim")
        steps = steps[at:] + steps[:at]
        v, rims, came = steps[0][1], [], None
        for s in steps:
            if s[0] == "meridian":
                if came is not None:
                    # Two meridians meet at an apex, where the loop runs
                    # along its level as far as closes its rims' turn.
                    apex = acos(-big / mpf(d["r"])) * (1 if v > 0 else -1)
                    turned = sum(u1 - u0 for _, u0, u1 in rims)
                    rims.append((apex, came, came - turned))
                v, came = v + s[1], s[2]
            else:
                v = s[1] + 2 * pi * nint((v - s[1]) / (2 * pi))
                rims.append((v, s[2], s[3]))
                came = None
        loops.append(rims)
    return loops, x, y, k


def add(a, b):
    return [x + y for x, y in zip(a, b, strict=True)]


def vector_area(d):
    """The closed loops' vector area."""
    twice = [mpf(0)] * 3
    for e in (e for lp in d["loops"] for e in lp):
        c, n, x, rad = vec(e["c"]), vec(e["n"]), vec(e["x"]), mpf(e["rad"])
        y = cross(n, x)
        t0, t1 = mpf(e["t0"]), mpf(e["t1"])
        if not e["forward"]:
            t0, t1 = t1, t0

        def at(t, c=c, x=x, y=y, rad=rad):
            return add(c, scale(add(scale(x, cos(t)), scale(y, sin(t))), rad))

        p0, p1 = at(t0), at(t1)
        arc = scale(cross(x, y), rad * rad * (t1 - t0))
        twice = add(twice, add(cross(c, sub(p1, p0)), arc))
        if e["ends"]:
            v0, v1 = vec(e["ends"][0]), vec(e["ends"][1])
            twice = add(twice, add(cross(v0, p0), cross(p1, v1)))
    return scale(twice, mpf(1) / 2)


def references(d):
    """The record's flux about the origin, area and shape term about `a`."""
    loops, x, y, k = chart(d)
    c, big, r = vec(d["c"]), mpf(d["R"]), mpf(d["r"])
    a = [mpf(p) + mpf(q) for p, q in zip(d["lever"], d["offset"], strict=True)]

    def about(p):
        w = sub(c, p)
        wx, wy, wk = dot(w, x), dot(w, y), dot(w, k)
        total = mpf(0)
        for rims in loops:
            for v, u0, u1 in rims:
                s, q = sin(v), cos(v)
                # The integrals of (R + r cos v) times 1, cos v and sin v.
                one = big * v + r * s
                by_cos = big * s + r * (v + s * q) / 2
                by_sin = -big * q + r * s * s / 2
                du = u1 - u0
                e_w = wx * (sin(u1) - sin(u0)) - wy * (cos(u1) - cos(u0))
                total -= r * (
                    du * (big * by_cos + r * one + wk * by_sin) + e_w * by_cos
                )
        return total

    area = -sum(
        r * (big * v + r * sin(v)) * (u1 - u0) for rims in loops for v, u0, u1 in rims
    )
    shape = about(a)
    return dot(a, vector_area(d)) + shape, abs(area), shape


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
            err = abs(mpf(d["flux"]) - flux) / area
            shape_err = abs(mpf(d["shape"]) - shape) / area
            area_err = abs(mpf(d["area"]) - area) / area
            lo, hi = mpf(d["iflux"][0]), mpf(d["iflux"][1])
            alo, ahi = mpf(d["iarea"][0]), mpf(d["iarea"][1])
            slo, shi = mpf(d["ishape"][0]), mpf(d["ishape"][1])
            held = lo <= flux <= hi and alo <= area <= ahi and slo <= shape <= shi
            if not held:
                missed.append(d["name"])
            print(
                f"{d['name']}: [{float(flux)!r}, {float(area)!r}, {float(shape)!r}]; "
                f"miss/A: flux {float(err):.1e}, shape {float(shape_err):.1e}, "
                f"area {float(area_err):.1e}; width/A: flux "
                f"{float((hi - lo) / area):.1e}, area {float((ahi - alo) / area):.1e}, "
                f"shape {float((shi - slo) / area):.1e}; "
                f"holds {held}"
            )
    if missed:
        sys.exit(f"intervals that miss their reference: {missed}")


if __name__ == "__main__":
    main()
