#!/usr/bin/env python3
"""The 50-digit references of `topo`'s curved-rim plane caps.

`quad_lane`'s row `a_cap_off_its_plane_reads_its_rims_strip` reads two caps
that stand well off their records, one bounded by a spiric and one by a
rational quadratic. Their stored values are exact `f64`s, written here as they
are there, and the reference is the definition that
`plane_face_mpmath.py` integrates. Run:

    python3 scripts/oracles/plane_cap_mpmath.py

It prints each cap's flux and area as the `f64`s on either side of them.
"""

import math

from mpmath import mpf
from plane_face_mpmath import reference


def around(x):
    y = float(x)
    if mpf(y) <= x:
        return y, math.nextafter(y, math.inf)
    return math.nextafter(y, -math.inf), y


def line(a, b):
    d = [y - x for x, y in zip(a, b, strict=True)]
    on = {"line": a, "dir": d}
    return {"on": on, "t0": 0, "t1": 1, "forward": True, "ends": [a, b]}


def rim(on, t0, t1, ends):
    return {"on": on, "t0": t0, "t1": t1, "forward": True, "ends": ends}


START, END = [0.5, 2.5, -0.875], [0.5, 2.5, 0.8125]
SPIRIC = {
    "major": 2,
    "minor": 1,
    "offset": 0.5,
    "axis": [0, 0, 1],
    "normal": [1, 0, 0],
}
P0, A, B = [0, 0, 0], [2, 0, 0.125], [0.0009765625, 2, 0.25]
RATIONAL = {
    "degree": 2,
    "knots": [0, 0, 0, 1, 1, 1],
    "control": [[2, 0, 0], [2, 2, 0.5], [0, 2, 0.25]],
    "weights": [1, 0.75, 1],
}
CAPS = {
    "a spiric": {
        "origin": [0.625, 0, 0],
        "normal": [1, 0.125, -0.25],
        "loops": [[rim(SPIRIC, -1, 1, [START, END]), line(END, START)]],
    },
    "a rational rim": {
        "origin": [0, 0, 0.5],
        "normal": [0.125, -0.25, 1],
        "loops": [[line(P0, A), rim(RATIONAL, 0, 1, [A, B]), line(B, P0)]],
    },
}

if __name__ == "__main__":
    for name, cap in CAPS.items():
        flux, area = reference({**cap, "about": [-0.5, 0.25, 1]})
        print(f"{name}: flux {around(flux)}, area {around(area)}")
