#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s plane face rows.

Reads the JSON lines `a_plane_face_reads_its_strip.rs`'s
`dump_for_the_plane_oracle` writes, one record per line: the stored plane
(`origin`, `normal`), the point `about` the flux is read about, the loops as
edges in traversal order (each carrier's stored values, its span and traversal,
and its vertices' stored points), and the code's `f64` and interval readings.

The reference is the definition of `[geom-brep.face-anchored.strip]`, the normal
taken to a unit `n`: with `h(x) = (x - origin).n` and `foot(x) = x - h n`, the
part of the plane inside the feet has the area `1/2 oint n.(foot x dfoot)`, and
the flux about `c` is `((origin - c).n) * area + oint h (x - c).(n x dx)`. Each
integral is a numerical quadrature over each edge's parameter of its carrier
evaluated from the stored values, a segment on each side joining the carrier's
end to its vertex. The kernel integrates the same integrals in closed form, in
another variable and about another point, so the two share no step past the
definition.

A carrier is read as its stored values: an ellipse stored about an anchor of its
own (`geom`'s anchored ellipse) is dumped as its centre and semi-axes, so this
says nothing of the digits that such a one keeps.

It prints, per record, the references in `repr` form (the rows' constants) and
the readings' errors and interval widths against them, relative to the area, and
exits non-zero if an interval misses its reference. Run:

    cargo nextest run -p geom-brep --run-ignored only \\
        -E 'test(dump_for_the_plane_oracle)' --no-capture \\
        | sed -n 's/^.*PLANEDUMP //p' > /tmp/plane.jsonl
    python3 scripts/oracles/plane_face_mpmath.py /tmp/plane.jsonl
"""

import json
import sys

from mpmath import cos, mp, mpf, quad, sin, sqrt

mp.dps = 50


def vec(a):
    return [mpf(x) for x in a]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b, strict=True))


def cross(a, b):
    return [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]


def plus(a, b, k=1):
    return [x + k * y for x, y in zip(a, b, strict=True)]


def scaled(a, k):
    return [x * k for x in a]


def segment(a, b):
    d = plus(b, a, -1)
    return (lambda t: (plus(a, d, t), d)), [mpf(0), mpf(1)]


def basis(knots, degree, t):
    """The B-spline basis of `degree` at `t`, by the recurrence."""
    last = max(i for i in range(len(knots) - 1) if knots[i] < knots[i + 1])
    n = [
        mpf(int(knots[i] <= t < knots[i + 1] or (i == last and t == knots[i + 1])))
        for i in range(len(knots) - 1)
    ]
    for k in range(1, degree + 1):
        n = [
            ((t - knots[i]) / (knots[i + k] - knots[i]) * n[i] if knots[i + k] > knots[i] else 0)
            + (
                (knots[i + k + 1] - t) / (knots[i + k + 1] - knots[i + 1]) * n[i + 1]
                if knots[i + k + 1] > knots[i + 1]
                else 0
            )
            for i in range(len(n) - 1)
        ]
    return n


def combined(points, weights):
    out = [mpf(0)] * 3
    for p, w in zip(points, weights, strict=True):
        out = plus(out, p, w)
    return out


def carrier(on, t0, t1):
    """The carrier's point and derivative at `t`, and its smooth pieces' ends."""
    if "line" in on:
        o, d = vec(on["line"]), vec(on["dir"])
        return (lambda t: (plus(o, d, t), d)), [t0, t1]
    if "centre" in on:
        c, axis, u = vec(on["centre"]), vec(on["axis"]), vec(on["u"])
        a, b = vec(on["semi"])
        v = cross(axis, u)

        def conic(t):
            at = plus(plus(c, u, a * cos(t)), v, b * sin(t))
            return at, plus(scaled(u, -a * sin(t)), v, b * cos(t))

        return conic, [t0 + (t1 - t0) * k / 4 for k in range(5)]
    if "major" in on:
        # About the origin, `m = axis x normal`: `n*d + m*f + axis*r*sin t`.
        axis, n = vec(on["axis"]), vec(on["normal"])
        big, r, d = mpf(on["major"]), mpf(on["minor"]), mpf(on["offset"])
        m = cross(axis, n)

        def spiric(t):
            rho = big + r * cos(t)
            f = sqrt(rho**2 - d**2)
            at = plus(plus(scaled(n, d), m, f), axis, r * sin(t))
            return at, plus(scaled(m, -r * rho * sin(t) / f), axis, r * cos(t))

        return spiric, [t0 + (t1 - t0) * k / 4 for k in range(5)]
    if "weights" in on:
        weights = vec(on["weights"])
        over = {
            **{k: on[k] for k in ("degree", "knots")},
            "control": [scaled(vec(p), w) for p, w in zip(on["control"], weights, strict=True)],
        }
        under = {**over, "control": [[w, 0, 0] for w in weights]}
        (above, ends), (below, _) = carrier(over, t0, t1), carrier(under, t0, t1)

        def rational(t):
            (a, da), ((w, *_), (dw, *_)) = above(t), below(t)
            at = scaled(a, 1 / w)
            return at, scaled(plus(da, at, -dw), 1 / w)

        return rational, ends
    k, knots, control = on["degree"], vec(on["knots"]), [vec(p) for p in on["control"]]
    slopes = [
        scaled(
            plus(control[i + 1], control[i], -1),
            mpf(k) / (knots[i + k + 1] - knots[i + 1]),
        )
        for i in range(len(control) - 1)
    ]

    def spline(t):
        return (
            combined(control, basis(knots, k, t)),
            combined(slopes, basis(knots[1:-1], k - 1, t)),
        )

    inner = sorted({x for x in knots if t0 < x < t1})
    return spline, [t0, *inner, t1]


def reference(r):
    origin, normal, about = vec(r["origin"]), vec(r["normal"]), vec(r["about"])
    n = scaled(normal, 1 / sqrt(dot(normal, normal)))
    area, strip = mpf(0), mpf(0)

    def add(path, ends, sign):
        nonlocal area, strip

        def swept(t):
            x, dx = path(t)
            x = plus(x, about, -1)
            foot = plus(x, n, -dot(x, n))
            return dot(n, cross(foot, dx)) / 2

        def stood(t):
            x, dx = path(t)
            h = dot(plus(x, origin, -1), n)
            return h * dot(plus(x, about, -1), cross(n, dx))

        area += sign * quad(swept, ends)
        strip += sign * quad(stood, ends)

    for loop in r["loops"]:
        for e in loop:
            t0, t1 = mpf(e["t0"]), mpf(e["t1"])
            path, ends = carrier(e["on"], t0, t1)
            add(path, ends, 1 if e["forward"] else -1)
            first, last = (t0, t1) if e["forward"] else (t1, t0)
            v0, v1 = vec(e["ends"][0]), vec(e["ends"][1])
            add(*segment(v0, path(first)[0]), 1)
            add(*segment(path(last)[0], v1), 1)
    return dot(plus(origin, about, -1), n) * area + strip, abs(area)


def main():
    missed = False
    for line in open(sys.argv[1], encoding="utf-8"):
        r = json.loads(line)
        flux, area = reference(r)
        print(f"    // {r['name']}\n    [{float(flux)!r}, {float(area)!r}],")
        for what, want in (("flux", flux), ("area", area)):
            lo, hi = vec(r["i" + what])
            held = lo <= want <= hi
            missed |= not held
            print(
                f"#   {what}: f64 off {float(abs(mpf(r[what]) - want) / area):.2e}, "
                f"interval {float((hi - lo) / area):.2e} wide"
                f"{'' if held else ', MISSES'}"
            )
    sys.exit(missed)


if __name__ == "__main__":
    main()
