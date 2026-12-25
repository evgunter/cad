#!/usr/bin/env python3
"""Review probe for PR 10814 (reviewer R2, second round): a corner whose second
edge leaves sixty degrees from its first, where the other face's edge touches
the first within the band.

`sixty.py <cases> <truth>`.

The first face is the wedge from the line `a` along `+x` to the line `b` at
sixty degrees and `beta` more. The second face is all the rest about the
point: from `b` round to the circle `c`, which touches `a` from below at
`(s0, 0)` and passes the point `z = 0.5 eps` under it. The two faces share the
edge's line `b` and kiss along `a`: they share no material, whatever `beta`
and `s0` are. With `s0 > 0` the circle's direction at the point leans towards
`b` by `delta = s0 / r`, so `c` is within sixty degrees of `b` for `beta` under
`delta` while `a` is not.

`small` cases have for a second face the corner under `a` only, from the line
straight down round to `c`. `mirror` cases are the same about the x axis.
"""
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import r2_10814_survey as R
import short_edges as SE

EPS = R.EPS
f = SE.f


def case(rc, lean, beta, small, mirror):
    s0 = lean * math.sqrt(EPS * rc)
    L = 0.5 * min(1.0, rc * 40)
    ang = math.radians(60) + beta
    m = -1.0 if mirror else 1.0
    pt = lambda x, y: (x, m * y)
    seg = lambda p: f"S {f(p[0])} {f(p[1])}"
    a_end, b_end = pt(L, 0.0), pt(L * math.cos(ang), L * math.sin(ang))
    b_far = pt(1.5 * L * math.cos(ang), 1.5 * L * math.sin(ang))
    # The circle under `a` (over it, mirrored), its top at (s0, 0).
    cy = -rc * m
    yq = cy + m * math.sqrt(rc * rc - s0 * s0)
    tq = math.atan2(yq - cy, 0.0 - s0)
    sweep = min(1.2, 0.6 * L / rc)
    if not mirror:
        # Counterclockwise: a, then b back to the point.
        xa = f"{seg(a_end)} {seg(b_end)} S 0.0 0.0"
        on_a = "V0"
        t0 = tq - sweep
        start = (s0 + rc * math.cos(t0), cy + rc * math.sin(t0))
        arc = f"C {f(s0)} {f(cy)} {f(rc)} {f(t0)} {f(tq)}"
        if small:
            yb = f"{arc} {seg(pt(0.0, -L))} {seg(start)}"
        else:
            yb = f"{arc} {seg(b_far)} {seg(pt(-L, L))} {seg(pt(-L, -L))} {seg(start)}"
        on_b = "V1"
    else:
        # Mirrored, the loops run the other way: b, then a back to the point.
        xa = f"{seg(b_end)} {seg(a_end)} S 0.0 0.0"
        on_a = "V0"
        t0 = tq + sweep
        start = (s0 + rc * math.cos(t0), cy + rc * math.sin(t0))
        arc = f"C {f(s0)} {f(cy)} {f(rc)} {f(tq)} {f(t0)}"
        if small:
            yb = f"{arc} {seg(pt(0.0, -L))} S 0.0 {f(yq)}"
        else:
            yb = f"{arc} {seg(pt(-L, -L))} {seg(pt(-L, L))} {seg(b_far)} S 0.0 {f(yq)}"
        on_b = "V0"
    return xa, yb, on_a, on_b, s0 / rc


def main(cases, truth_path):
    truth, lines = {}, []
    for rc in (1.0, 0.01):
        for lean in (1.0, -1.0, 0.6):
            for share in (-2.0, -0.5, 0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.5, 3.0):
                for small in (False, True):
                    for mirror in (False, True):
                        delta = math.sqrt(EPS * rc) / rc
                        beta = share * delta
                        xa, yb, on_a, on_b, d = case(rc, lean, beta, small, mirror)
                        ref = SE.reference(xa, yb, (0.0, 0.0), 0.2 * min(1.0, rc * 40), 300 * EPS)
                        if ref is None:
                            print("not simple", rc, lean, share, small, mirror)
                            continue
                        name = f"sixty{len(lines)}"
                        lines.append(f"F {name} | {xa} | {yb} | 0.0 0.0 | {on_a} | {on_b}")
                        truth[name] = {**ref, "rc": rc, "lean": lean, "share": share, "small": small,
                                       "mirror": mirror}
    open(cases, "w").write("\n".join(lines) + "\n")
    json.dump(truth, open(truth_path, "w"))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
