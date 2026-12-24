#!/usr/bin/env python3
"""The 60-digit oracle behind `geom-brep`'s cylinder face rows.

Reads the JSON lines `a_cylinder_face_reads_no_datum_at_a_lever.rs`'s
`dump_for_the_mpmath_oracle` writes, one record per line: the stored
cylinder (`o` its axis origin, `k` its axis, `R` its radius), its rims (each
circle's stored centre `c` and first axis `x`, its span `t0..t1` and
traversal), the face's anchor (`lever` and `offset`, `a = lever + offset`
read exactly), the point `c` the flux is about (`about`), and the code's
`f64` and interval readings.

Every record is a wall between two rims at levels `v0 < v1`, the lower one
traversed forward through `t0..t1` (a strip's rulings, a band's none). Its
flux about `c`, area and shape term about `a` are, from the STORED values
at 60 digits,

    flux  = R h (R du + (o - c).J),    area = R du h,
    shape = R h (R du + (o - a).J),

with `h = v1 - v0` read along the stored axis, `du = t1 - t0` and
`J = x (sin t1 - sin t0) - y (cos t1 - cos t0)`, `x` the first rim's first
axis squared to `k` and `y = k x x`: `x.n` integrates to `R + o.n` over the
wall, `n` its outward normal.

It prints, per record, the references in `repr` form (the rows' constants),
the readings' errors and interval widths against them, relative to the
area, and the rims' stored centres' greatest distance off the stored axis,
and exits non-zero if an interval misses its reference. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(dump_for_the_mpmath_oracle)' --no-capture \\
        | sed -n 's/^.*CYLDUMP //p' > /tmp/cyl.jsonl
    python3 scripts/oracles/cylinder_face_mpmath.py /tmp/cyl.jsonl
"""

import json
import sys

from mpmath import cos, mp, mpf, sin, sqrt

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


def references(d):
    """The record's flux, area and shape term at 60 digits."""
    o, k, r = vec(d["o"]), unit(vec(d["k"])), mpf(d["R"])
    rims = d["rims"]
    first = rims[0]
    x = vec(first["x"])
    x = unit(sub(x, scale(k, dot(x, k))))
    y = cross(k, x)
    levels = [dot(sub(vec(rim["c"]), o), k) for rim in rims]
    h = levels[1] - levels[0]
    t0, t1 = mpf(first["t0"]), mpf(first["t1"])
    du = t1 - t0
    j = sub(scale(x, sin(t1) - sin(t0)), scale(y, cos(t1) - cos(t0)))
    a = [mpf(p) + mpf(q) for p, q in zip(d["lever"], d["offset"], strict=True)]
    c = vec(d["about"])
    flux = r * h * (r * du + dot(sub(o, c), j))
    area = r * du * h
    shape = r * h * (r * du + dot(sub(o, a), j))
    return flux, area, shape


def off_axis(d):
    """The rims' centres' greatest distance off the stored axis."""
    o, k = vec(d["o"]), unit(vec(d["k"]))
    miss = [cross(sub(vec(rim["c"]), o), k) for rim in d["rims"]]
    return max(sqrt(dot(m, m)) for m in miss)


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: cylinder_face_mpmath.py DUMP.jsonl")
    missed = []
    with open(sys.argv[1], encoding="utf-8") as dump:
        for line in dump:
            line = line.strip()
            if not line:
                continue
            d = json.loads(line)
            flux, area, shape = references(d)
            a = [mpf(p) + mpf(q) for p, q in zip(d["lever"], d["offset"], strict=True)]
            err = abs(mpf(d["flux"]) - flux) / area
            area_err = abs(mpf(d["area"]) - area) / area
            lo, hi = mpf(d["iflux"][0]), mpf(d["iflux"][1])
            alo, ahi = mpf(d["iarea"][0]), mpf(d["iarea"][1])
            held = lo <= flux <= hi and alo <= area <= ahi
            if not held:
                missed.append(d["name"])
            print(
                f"{d['name']}: flux {float(flux)!r}, area {float(area)!r}, "
                f"shape {float(shape)!r}; f64 flux miss/A {float(err):.2e}, "
                f"area miss/A {float(area_err):.2e}; interval flux width/A "
                f"{float((hi - lo) / area):.2e}, area width/A "
                f"{float((ahi - alo) / area):.2e}, holds {held}; "
                f"|a| {float(sqrt(dot(a, a))):.3e}, off axis {float(off_axis(d)):.2e}"
            )
    if missed:
        sys.exit(f"intervals that miss their reference: {missed}")


if __name__ == "__main__":
    main()
