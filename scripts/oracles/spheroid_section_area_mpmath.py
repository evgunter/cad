#!/usr/bin/env python3
"""The 40-digit oracle behind `geom-brep`'s rows of spheroid faces with an
edge aslant (`a_spheroid_face_with_an_edge_aslant.rs`).

On the unit sphere, a plane at `d` from the centre whose axis leans `tilt`
from the polar one cuts a cap about that axis. The spheroid of equatorial
radius 1 and polar radius `c` is that sphere stretched, and its area element
is `w(s) = sqrt(c^2 + (1 - c^2) s^2)` times the sphere's at the sine `s` of
the latitude. For each `(c, tilt, d)` this prints

  - the area of the cap's image, by quadrature over the sine of `w` times
    the azimuth the cap spans there, `2 acos((d - s cos tilt) / (sqrt(1 -
    s^2) sin tilt))`;
  - where the cap holds the north pole, the area and the sphere's area of
    the piece from the pole down to the plane between the azimuths -0.4 and
    1.9, by quadrature over the azimuth of the textbook's antiderivative.

Then, for the unit rows of the edge rule itself (`props/quad/spheroid_rim.rs`),
the integral of `(W(s) - W(1) s) dphi` once round the plane's circle, `W`
being the antiderivative of `w` from the equator, by quadrature over the
circle's own turn.

The kernel integrates another form along the edge. Where the cap holds the
pole, the second reading over the whole turn is held to the first, and the
third to what the first leaves of `W(1)` times the sphere's cap, and the
script exits non-zero where they part. Run (mpmath):

    python3 scripts/oracles/spheroid_section_area_mpmath.py
"""

import sys

from mpmath import acos, asin, asinh, atan2, cos, mp, mpf, pi, quad, sin, sqrt

mp.dps = 40

POLAR = [1.0, 1.5, 10.0, 100.0, 0.1, 0.01]
SECTIONS = [(0.7, 0.3), (0.3, 0.95), (1.2, 0.2), (0.8, 0.717), (0.9, 0.9), (1.5, 0.6)]
AZIMUTHS = (mpf("-0.4"), mpf("1.9"))


def stretch(c, s):
    return sqrt(c * c + (1 - c * c) * s * s)


def rise(c, s):
    """The integral of `w` from the equator to `s`."""
    e2 = 1 - c * c
    if e2 == 0:
        return s
    e = sqrt(abs(e2))
    turn = asinh(e * s / c) if e2 > 0 else asin(e * s / c)
    return (s * stretch(c, s) + c * c / e * turn) / 2


def cap(c, tilt, d):
    reach = acos(d)
    low, high = cos(tilt + reach), cos(tilt - reach)
    whole = rise(c, mpf(1)) - rise(c, high) if reach > tilt else mpf(0)

    def width(s):
        at = (d - s * cos(tilt)) / (sqrt(1 - s * s) * sin(tilt))
        return 2 * acos(max(min(at, mpf(1)), mpf(-1)))

    near = [low + (high - low) * mpf(k) / 8 for k in range(8)]
    near += [high - (high - low) * mpf(8) ** -k for k in range(2, 6)] + [high]
    # An oblate element turns at the equator, over a width of `c`.
    near += [k * c for k in range(-8, 9, 2) if low < k * c < high]
    near.sort()
    return 2 * pi * whole + quad(
        lambda s: width(s) * stretch(c, s), near, maxdegree=10
    )


def wedge(c, tilt, d, lo, hi):
    def foot(phi):
        a, b = cos(tilt), sin(tilt) * cos(phi)
        return cos(atan2(b, a) + acos(d / sqrt(a * a + b * b)))

    stops = [lo + (hi - lo) * mpf(k) / 16 for k in range(17)]
    # An oblate element turns where the plane crosses the equator.
    if d < sin(tilt):
        turn = acos(d / sin(tilt))
        near = [side * turn + k * c for side in (-1, 1) for k in range(-8, 9, 2)]
        stops = sorted(stops + [phi for phi in near if lo < phi < hi])
    top = rise(c, mpf(1))
    area = quad(lambda phi: top - rise(c, foot(phi)), stops, maxdegree=8)
    return area, quad(lambda phi: 1 - foot(phi), stops, maxdegree=8)


def rim(c, tilt, d):
    r, top = sqrt(1 - d * d), rise(c, mpf(1))

    def form(t):
        s = d * cos(tilt) - r * sin(tilt) * cos(t)
        sweep = r * r * cos(tilt) + d * r * sin(tilt) * cos(t)
        return (rise(c, s) - top * s) / (1 - s * s) * sweep

    stops = [pi * mpf(k) / 32 for k in range(33)]
    across = d * cos(tilt) / (r * sin(tilt))
    if abs(across) < 1:
        near = [acos(across) + k * c for k in range(-8, 9, 2)]
        stops = sorted(stops + [t for t in near if 0 < t < pi])
    return 2 * quad(form, stops, maxdegree=10)


def main():
    parted = 0
    print("    // The edge rule's: tilt, d, c and the integral.")
    for tilt, d in SECTIONS[:4]:
        for c in POLAR[1:]:
            t, h, k = mpf(tilt), mpf(d), mpf(c)
            own = rim(k, t, h)
            left = 2 * pi * (1 - h) * rise(k, mpf(1)) - cap(k, t, h)
            if abs(own - left) > mpf(10) ** -25:
                print(f"    // PARTED {tilt}, {d}, {c}: {own} {left}")
                parted += 1
            print(f"    ({tilt!r}, {d!r}, {c!r}, {float(own)!r}),")
    for c in POLAR:
        print(f"    ({c!r}, [")
        for tilt, d in SECTIONS:
            t, h, k = mpf(tilt), mpf(d), mpf(c)
            area = cap(k, t, h)
            piece = "None"
            if h < cos(t):
                met, _ = wedge(k, t, h, -pi, pi)
                if abs(area / met - 1) > mpf(10) ** -25:
                    print(f"    // PARTED {tilt}, {d}: {area} {met}")
                    parted += 1
                own, sphere = wedge(k, t, h, *AZIMUTHS)
                piece = f"Some(({float(own)!r}, {float(sphere)!r}))"
            print(f"        (({tilt!r}, {d!r}), {float(area)!r}, {piece}),")
        print("    ]),")
    return 1 if parted else 0


if __name__ == "__main__":
    sys.exit(main())
