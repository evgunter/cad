#!/usr/bin/env python3
"""The 50-digit oracle behind `geom-brep`'s spheroid face rows.

For each spheroid of radii `(a, c)` and each band of latitude in
`a_spheroid_face_measures_its_closed_form.rs`, the area of the band per
radian of azimuth, and that area's derivative in `c`, by quadrature of the
chart's own area element

    A(a, c) = a * int cos v * sqrt(a^2 sin^2 v + c^2 cos^2 v) dv,

which is not the kernel's closed form (`props::curved::spheroid`). It is
met here by the textbook's: the antiderivative in the arcsine (prolate) or
the area hyperbolic sine (oblate) of the eccentricity. A latitude of +-90
degrees is the pole, exactly; any other is its `f64` in radians.

It prints the rows' constants in `repr` form, and exits non-zero where its
two readings part. Run (mpmath):

    python3 scripts/oracles/spheroid_area_mpmath.py
"""

import sys

from mpmath import asin, asinh, cos, mp, mpf, pi, quad, sin, sqrt

mp.dps = 50

RADII = [
    (1.0, 1.0),
    (1.0, 10.0),
    (10.0, 1.0),
    (1.0, 2.0),
    (2.0, 0.75),
    (1.0, 1.0000000596046448),
    (1.0, 0.9999999403953552),
    (0.02, 0.03),
]
SOUTH, NORTH = "south", "north"
BANDS = [
    (SOUTH, NORTH),
    (0.4, NORTH),
    (SOUTH, -0.9),
    (1.5, NORTH),
    (SOUTH, 0.3),
    (-0.35, 0.8),
    (0.5, 0.501),
    (1.4, 1.41),
]


def latitude(v):
    return {SOUTH: -pi / 2, NORTH: pi / 2}.get(v) if isinstance(v, str) else mpf(v)


def by_quadrature(a, c, lo, hi):
    stops = [lo] + ([mpf(0)] if lo < 0 < hi else []) + [hi]

    def root(v):
        return sqrt((a * sin(v)) ** 2 + (c * cos(v)) ** 2)

    area = a * quad(lambda v: cos(v) * root(v), stops, maxdegree=12)
    slope = a * quad(lambda v: c * cos(v) ** 3 / root(v), stops, maxdegree=12)
    return area, slope


def by_the_textbook(a, c, lo, hi):
    """`a * int sqrt(c^2 + (a^2 - c^2) s^2) ds`."""
    e2 = a * a - c * c

    def at(s):
        if e2 == 0:
            return c * s
        e = sqrt(abs(e2))
        turn = asinh(e * s / c) if e2 > 0 else asin(e * s / c)
        return (s * sqrt(c * c + e2 * s * s) + c * c / e * turn) / 2

    return a * (at(sin(hi)) - at(sin(lo)))


def main():
    parted = 0
    for a, c in RADII:
        print(f"    // {a!r}, {c!r}")
        for band in BANDS:
            lo, hi = map(latitude, band)
            area, slope = by_quadrature(mpf(a), mpf(c), lo, hi)
            met = by_the_textbook(mpf(a), mpf(c), lo, hi)
            if abs(area / met - 1) > mpf(10) ** -25:
                print(f"    // PARTED {band}: {area} {met}")
                parted += 1
            print(f"    [{float(area)!r}, {float(slope)!r}],")
    return 1 if parted else 0


if __name__ == "__main__":
    sys.exit(main())
