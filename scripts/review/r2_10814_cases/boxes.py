#!/usr/bin/env python3
"""Review probe for PR 10814 (reviewer R2, second round): pairs of courses for
`touch_arc::about` and `touch_arc::beside`, a point of both anywhere in a
touch's arc and either curve stopping in it, at its end or far out.

`boxes.py <cases>`. Run with `R2_BOX=<half width>`: the runner reads each case
at an `Interval` box about its numbers and at members of the box, and writes
`DENIED_BY=` where a member's answer denies the box's.
"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import r2_10814_survey as R

EPS = R.EPS


def main(path):
    rng = random.Random(78)
    out = []
    pairs = 0
    while pairs < 40:
        ka, kb = rng.choice("LCE"), rng.choice("LCE")
        if ka == kb == "L":
            continue
        p, tp, _ = R.carrier(rng, ka, rng.random() < 0.5, 0.0)
        gap = rng.choice([0, 0.5, -0.5, 0.85]) * EPS
        q, tq, rq = R.carrier(rng, kb, rng.random() < 0.5, gap)
        reach = R.band_reach(p, q, tq, rq, 0.9 * EPS)
        if reach is None or not (1e-6 < max(reach) < 3e-3):
            continue
        reach = max(reach)
        pairs += 1
        for f in (0.0, 0.4, -0.7, 1.0, 3.0, -4.4, 4.6):
            tb = tq + f * reach
            ta = R.foot(p, q.pt(tb), tp)
            for way in (1, -1):
                for long in (0.5, 1.0, 3.16, 4.47, 6.0):
                    tb_end = tb + way * long * reach
                    ta_end = R.foot(p, q.pt(tb_end), ta)
                    far_a = (ta - 1.0, ta + 1.0)
                    far_b = (tb - 1.0, tb + 1.0)
                    end_b = (tb - 1.0, tb_end) if way > 0 else (tb_end, tb + 1.0)
                    end_a = (ta - 1.0, ta_end) if ta_end > ta else (ta_end, ta + 1.0)
                    for k, (sa, sb) in enumerate(((far_a, end_b), (end_a, far_b), (end_a, end_b))):
                        if sa[1] - sa[0] < 1e-9 or sb[1] - sb[0] < 1e-9:
                            continue
                        name = f"b{pairs}f{f}w{way}l{long}k{k}"
                        out.append(
                            f"K {name} | {p.spec()} {sa[0]!r} {sa[1]!r} {ta!r} | {q.spec()} {sb[0]!r} {sb[1]!r} {tb!r}"
                        )
    open(path, "w").write("\n".join(out) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
