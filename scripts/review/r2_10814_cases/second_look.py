#!/usr/bin/env python3
"""Review probe for PR 10814 (reviewer R2, second round): a second look at each
corner reading that `r2_10814_survey.py cmp` counts wrong.

`second_look.py <cases> <truth> <out> [least radius in eps]`.

The first reference asks out to nine tenths of the shorter edge, where a
face's far side, or a second crossing of the two curves, can put material that
is no part of the corner at the point. Here the faces are asked again on
circles about the point that stop short of the nearest piece of either loop
which does not pass through the point, and short of the place where the two
edges through the point first stand more than ten eps apart on the other side
from where they started (a second crossing). A reading is wrong only if it
denies this reference too.
"""
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import r2_10814_survey as R

EPS = R.EPS


def second_crossing(loop_a, loop_b, q):
    """How far from the point an edge of the first loop through it comes to
    stand past ten eps on both sides of an edge of the second through it."""
    out = math.inf
    for pa in loop_a:
        if min(np.hypot(*(pa.p0 - q)), np.hypot(*(pa.p1 - q))) > 100 * EPS and pa.dist(q[None, :])[0] > 100 * EPS:
            continue
        for pb in loop_b:
            if pb.dist(q[None, :])[0] > 100 * EPS:
                continue
            fr = np.linspace(0, 1, 4001)
            pts = np.array([pa.frac(x) for x in fr])
            rho = np.hypot(*(pts - q).T)
            side = pb.curve.implicit(pts)
            scale = np.abs(side).max() or 1.0
            # The implicit value as a length, roughly: by its slope far out.
            far = np.argmax(np.abs(side))
            reach = np.hypot(*(pts[far] - pb.curve.pt(R.foot(pb.curve, pts[far], 0.0)))) if hasattr(pb.curve, "pt") else 1.0
            metres = side * (reach / scale) if scale else side
            order = np.argsort(rho)
            seen = 0
            for i in order:
                if abs(metres[i]) > 10 * EPS:
                    s = 1 if metres[i] > 0 else -1
                    if seen and s != seen:
                        out = min(out, rho[i])
                        break
                    seen = s
    return out


def look(cases, truth_path, out_path, least):
    truth = json.load(open(truth_path))
    lines = {l.split()[1]: l for l in open(cases)}
    tally = {}
    for line in open(out_path):
        tok = line.split()
        if tok[0] != "F" or tok[2] == "PANIC":
            continue
        name = tok[1]
        want = truth[name]
        wrong = []
        for item in tok[2:]:
            key, said = item.split("=", 1)
            reader, order = key.split("_")
            if reader in ("faces", "arcs", "tangs", "tango") or said.startswith("U"):
                continue
            ref = R.READERS[reader]
            ref = want[ref + "_" + order if ref == "opposite" else ref]
            if ref is not None and (said == "T") != ref:
                wrong.append((key, said))
        if not wrong:
            continue
        la, lb, q, _, _ = R.parse_case(lines[name])
        most = 0.9 * min(R.clearance(la, q), R.clearance(lb, q), second_crossing(la, lb, q), second_crossing(lb, la, q))
        if most <= least * EPS * 1.5:
            for key, said in wrong:
                tally[(key.split("_")[0], "no room for a second look")] = tally.get((key.split("_")[0], "no room for a second look"), 0) + 1
            continue
        got = [R.share(la, lb, q, rho) for rho in np.geomspace(least * EPS, most, 50)]
        deep = [max(m[i] for m in got) for i in range(3)]
        again = [True if d > 6 * EPS else (False if d < 0.3 * EPS else None) for d in deep]
        for key, said in wrong:
            reader, order = key.split("_")
            i = 0 if R.READERS[reader] == "same" else (1 if order == "ab" else 2)
            ref = again[i]
            kind = "in the band on a second look" if ref is None else ("right on a second look" if (said == "T") == ref else "WRONG TWICE")
            tally[(reader, kind)] = tally.get((reader, kind), 0) + 1
            if kind == "WRONG TWICE":
                print("WRONG TWICE", name, key, said, "deepest", [round(d / EPS, 2) for d in deep], "to", f"{most:.3e}", {k: v for k, v in want.items() if k not in ("deepest",)})
    for k, v in sorted(tally.items()):
        print(v, k)


if __name__ == "__main__":
    look(sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4]) if len(sys.argv) > 4 else 20.0)
