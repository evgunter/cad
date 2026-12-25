#!/usr/bin/env python3
"""Review probe for PR 10814 (reviewer R2, second round): two corners at a point
in a touch's arc, whose edges stop anywhere: inside the arc, at its end, or far
out of it, the two alike or not.

`short_edges.py <seed> <count> <cases> <truth>`.

Two curves pass at the origin: a touch, a near miss or a shallow lens (`gap`,
in eps). One is a circle about a point below, or the line `y = 0`. The other
is a circle inside the first, a circle above it, or an ellipse above it. The
corner's point is on both within the band, `s0` reaches along from the nearest
pass. Each face has one edge along its curve from the point, left or right,
`la` or `lb` reaches long, and lies left or right of it; its other edge is a
segment at 26, 90 or 150 degrees. The first face may also have the point inside
its edge.

**The reference** is the one of `r2_10814_survey.py` (ray casting against the
exact loops), asked on circles about the point out to nine tenths of the
shorter edge: the faces share material where some point there is inside both
by six eps or more, share none where none is inside both by 0.3 eps, and the
case has no reference answer between.
"""
import json
import math
import os
import random
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import r2_10814_survey as R

EPS = R.EPS
H = math.pi / 2


def f(x):
    return repr(float(x))


class Circ:
    def __init__(self, cx, cy, r):
        self.c, self.r = (cx, cy), r

    def at_x(self, x, upper):
        """The parameter of the point above (or below) the centre at `x`."""
        a = math.acos(max(-1.0, min(1.0, (x - self.c[0]) / self.r)))
        return a if upper else -a

    def pt(self, t):
        return (self.c[0] + self.r * math.cos(t), self.c[1] + self.r * math.sin(t))

    def arc(self, t0, t1):
        return f"C {f(self.c[0])} {f(self.c[1])} {f(self.r)} {f(t0)} {f(t1)}"

    def step(self, ln):
        return ln / self.r

    def tangent(self, t, ccw):
        s = 1.0 if ccw else -1.0
        return (-s * math.sin(t), s * math.cos(t))


class Oval:
    """An ellipse above the origin, its lower tip at `(0, gap)`."""

    def __init__(self, a, b, gap):
        self.a, self.b, self.c = a, b, (0.0, gap + b)

    def at_x(self, x, upper):
        return -math.acos(max(-1.0, min(1.0, x / self.a)))

    def pt(self, t):
        return (self.a * math.cos(t), self.c[1] + self.b * math.sin(t))

    def arc(self, t0, t1):
        return f"E 0.0 {f(self.c[1])} {f(self.a)} {f(self.b)} 0.0 {f(t0)} {f(t1)}"

    def step(self, ln):
        return ln / self.a

    def tangent(self, t, ccw):
        s = 1.0 if ccw else -1.0
        v = (-s * self.a * math.sin(t), s * self.b * math.cos(t))
        n = math.hypot(*v)
        return (v[0] / n, v[1] / n)


class Flat:
    """The line `y = 0`, its parameter `x`."""

    def at_x(self, x, upper):
        return x

    def pt(self, t):
        return (t, 0.0)

    def step(self, ln):
        return ln

    def tangent(self, t, ccw):
        return (1.0 if ccw else -1.0, 0.0)


def face(curve, tq, right, ln, left_of, alpha, thru=False):
    """The loop of a corner at the curve's parameter `tq`: its edge runs `ln`
    to the right (or left) and the face is to the left of that way (or right).
    Returns the loop's text, where the point is on it, and its other edge's
    length."""
    # Whether the parameter rises going that way: a circle below runs right
    # with its parameter falling, one above (lower half) with it rising.
    q = curve.pt(tq)
    probe = curve.pt(tq + 1e-6)
    rises_right = probe[0] > q[0]
    ccw = rises_right == right
    dt = curve.step(ln) * (1.0 if ccw else -1.0)
    t_end = tq + dt
    t_back = tq - dt if thru else tq
    d = curve.tangent(tq, ccw)
    turn = alpha if left_of else -alpha
    c, s = math.cos(turn), math.sin(turn)
    out = 0.7 * ln
    p3 = (q[0] + out * (c * d[0] - s * d[1]), q[1] + out * (s * d[0] + c * d[1]))
    end, back = curve.pt(t_end), curve.pt(t_back)

    def run(t0, t1):
        if isinstance(curve, Flat):
            return f"S {f(curve.pt(t1)[0])} {f(curve.pt(t1)[1])}"
        return curve.arc(t0, t1)

    seg = lambda p: f"S {f(p[0])} {f(p[1])}"
    if left_of:
        # back -> end along the curve, then to p3, then home.
        if isinstance(curve, Flat):
            # A line has no first conic piece: start at `back`.
            text = f"{seg(end)} {seg(p3)} {seg(back)}"
            start = back
            where = "E0" if thru else "V0"
        else:
            text = f"{run(t_back, t_end)} {seg(p3)} {seg(back)}"
            where = "E0" if thru else "V0"
    else:
        # end -> back along the curve, then to p3, then to end.
        if isinstance(curve, Flat):
            text = f"{seg(back)} {seg(p3)} {seg(end)}"
            where = "E0" if thru else "V1"
        else:
            text = f"{run(t_end, t_back)} {seg(p3)} {seg(end)}"
            where = "E0" if thru else "V1"
    if isinstance(curve, Flat):
        # The loop's first piece is a segment, which starts where the last
        # piece stops: the last token is the loop's first point.
        first = back if left_of else end
        last = text.split(" S ")
        text = " S ".join(last[:-1]) + f" S {f(first[0])} {f(first[1])}"
    return text, where, out


def simple(loop):
    """Whether the loop is closed, simple and counterclockwise, at any size."""
    polys = [p.poly() for p in loop]
    size = max(np.hypot(*(p.p1 - p.p0)) for p in loop)
    for i, p in enumerate(loop):
        if np.hypot(*(p.p1 - loop[(i + 1) % len(loop)].p0)) > 1e-6 * size:
            return False
    pts = np.concatenate([p[:-1] for p in polys])
    n = len(pts)
    nxt = np.roll(pts, -1, axis=0)
    area = 0.5 * np.sum(pts[:, 0] * nxt[:, 1] - nxt[:, 0] * pts[:, 1])
    if area <= 1e-3 * size * size:
        return False
    a, b = pts[:, None, :], nxt[:, None, :]
    c, d = pts[None, :, :], nxt[None, :, :]

    def orient(p, q, r):
        return (q[..., 0] - p[..., 0]) * (r[..., 1] - p[..., 1]) - (q[..., 1] - p[..., 1]) * (
            r[..., 0] - p[..., 0]
        )

    hit = (orient(a, b, c) * orient(a, b, d) < 0) & (orient(c, d, a) * orient(c, d, b) < 0)
    idx = np.arange(n)
    near = (np.abs(idx[:, None] - idx[None, :]) % (n - 1)) <= 1
    return not np.any(hit & ~near)


def gap_between(first, second, x):
    """How far apart the two stand at `x`, the second above the first."""
    ya = first.pt(first.at_x(x, True))[1]
    if isinstance(second, Circ) and second.c[1] < 0:
        yb = second.pt(second.at_x(x, True))[1]
        return ya - yb
    yb = second.pt(second.at_x(x, False))[1]
    return yb - ya


def pose(rng):
    family = rng.choice(["inner", "inner-flat", "outer", "line", "oval", "line-oval"])
    gap = rng.choice([0.0, 0.0, 0.5, -0.5, 0.85, -0.85]) * EPS
    if family in ("inner", "inner-flat"):
        big = 1.0
        small = big - 1e-4 if family == "inner-flat" else rng.choice([0.5, 0.8])
        first = Circ(0.0, -big, big)
        second = Circ(0.0, -small - gap, small)
        bend = 1.0 / small - 1.0 / big
    elif family == "outer":
        small = rng.choice([0.7, 2.0])
        first = Circ(0.0, -1.0, 1.0)
        second = Circ(0.0, small + gap, small)
        bend = 1.0 / small + 1.0
    elif family == "line":
        small = rng.choice([0.6, 2.0])
        first = Flat()
        second = Circ(0.0, small + gap, small)
        bend = 1.0 / small
    else:
        a, b = rng.choice([(1.3, 0.6), (0.9, 0.5)])
        first = Flat() if family == "line-oval" else Circ(0.0, -1.0, 1.0)
        second = Oval(a, b, gap)
        bend = b / (a * a) + (0.0 if family == "line-oval" else 1.0)
    reach = math.sqrt(2.0 * EPS / bend)
    s0 = rng.choice([0.0, 0.0, 0.3, -0.3, 0.7, -0.7]) * reach
    if abs(gap_between(first, second, s0)) > 0.9 * EPS:
        return None
    la, lb = rng.choice(
        [(0.3, 0.3), (0.3, 30), (30, 0.3), (2, 2), (2, 30), (30, 2), (4.6, 4.6), (8, 8), (8, 300),
         (300, 8), (30, 30), (0.6, 8), (1.2, 1.2), (3.5, 60), (60, 3.5), (300, 300)]
    )
    la, lb = la * reach, lb * reach
    if max(la, lb) > 0.5:
        return None
    right_a, right_b = rng.choice([(True, True), (False, False), (True, False), (False, True)])
    left_a, left_b = rng.random() < 0.5, rng.random() < 0.5
    alpha_a, alpha_b = (math.radians(rng.choice([26, 90, 90, 150])) for _ in range(2))
    thru = rng.random() < 0.25
    ta = first.at_x(s0, True)
    lower = isinstance(second, Circ) and second.c[1] < 0
    tb = second.at_x(s0, lower)
    xa, on_a, out_a = face(first, ta, right_a, la, left_a, alpha_a, thru)
    yb, on_b, out_b = face(second, tb, right_b, lb, left_b, alpha_b)
    q = second.pt(tb)
    line = f"{xa} | {yb} | {f(q[0])} {f(q[1])} | {on_a} | {on_b}"
    loop_a, loop_b = R.parse_loop(xa), R.parse_loop(yb)
    if not (simple(loop_a) and simple(loop_b)):
        return None
    q = np.array(q)
    most = 0.9 * min(la, lb, out_a / 0.7, out_b / 0.7)
    radii = np.geomspace(min(20 * EPS, 0.1 * most), most, 40)
    got = [R.share(loop_a, loop_b, q, rho) for rho in radii]

    def said(i):
        deepest = max(m[i] for m in got)
        return True if deepest > 6 * EPS else (False if deepest < 0.3 * EPS else None)

    truth = {
        "same": said(0), "opposite_ab": said(1), "opposite_ba": said(2), "faces": None,
        "family": family, "gap": gap / EPS, "s0": s0 / reach, "la": la / reach, "lb": lb / reach,
        "ways": [right_a, right_b], "left": [left_a, left_b], "thru": thru,
        "alpha": [round(math.degrees(alpha_a)), round(math.degrees(alpha_b))],
        "deepest": [max(m[i] for m in got) / EPS for i in range(3)],
    }
    return line, truth


class Ell:
    """An ellipse about the origin, its long axis along x."""

    def __init__(self, a, b):
        self.a, self.b = a, b

    def pt(self, t):
        return (self.a * math.cos(t), self.b * math.sin(t))

    def speed(self, t):
        return math.hypot(self.a * math.sin(t), self.b * math.cos(t))

    def arc(self, t0, t1):
        return f"E 0.0 0.0 {f(self.a)} {f(self.b)} 0.0 {f(t0)} {f(t1)}"

    def step(self, ln):
        return ln / self.speed(self.t_at)

    def tangent(self, t, ccw):
        s = 1.0 if ccw else -1.0
        v = (-s * self.a * math.sin(t), s * self.b * math.cos(t))
        n = math.hypot(*v)
        return (v[0] / n, v[1] / n)


def reference(xa, yb, q, most, least):
    loop_a, loop_b = R.parse_loop(xa), R.parse_loop(yb)
    if not (simple(loop_a) and simple(loop_b)):
        return None
    got = [R.share(loop_a, loop_b, np.array(q), rho) for rho in np.geomspace(least, most, 40)]

    def said(i):
        deepest = max(m[i] for m in got)
        return True if deepest > 6 * EPS else (False if deepest < 0.3 * EPS else None)

    return {"same": said(0), "opposite_ab": said(1), "opposite_ba": said(2), "faces": None,
            "deepest": [max(m[i] for m in got) / EPS for i in range(3)]}


def osculating(cases, truth_path):
    """A circle that osculates an ellipse at a point off its axes, or all but:
    the two cross there with one tangent and one bend, so the gap between them
    is a cubic and no touch's convex one."""
    truth, lines = {}, []
    for t0 in (0.9, 2.3):
        for rel in (0.0, 1e-5, -1e-5, 1e-4, -1e-4, 1e-3, -1e-3, 1e-2, -1e-2):
            for off in (0.0, 0.5):
                for ln in (2e-3, 2e-2):
                    for right in (True, False):
                        for left_a in (True, False):
                            for left_b in (True, False):
                                e = Ell(1.3, 0.6)
                                e.t_at = t0
                                p = e.pt(t0)
                                sp = e.speed(t0)
                                kappa = e.a * e.b / sp**3
                                tan = e.tangent(t0, True)
                                inward = (-tan[1], tan[0])
                                rad = (1.0 / kappa) * (1.0 + rel)
                                c = (p[0] + inward[0] * (rad + off * EPS), p[1] + inward[1] * (rad + off * EPS))
                                circ = Circ(c[0], c[1], rad)
                                tb = math.atan2(p[1] - c[1], p[0] - c[0])
                                xa, on_a, _ = face(e, t0, right, ln, left_a, math.radians(90))
                                yb, on_b, _ = face(circ, tb, right, ln, left_b, math.radians(90))
                                q = circ.pt(tb)
                                ref = reference(xa, yb, q, 0.9 * ln, 1e-5)
                                if ref is None:
                                    continue
                                name = f"osc{len(lines)}"
                                lines.append(f"F {name} | {xa} | {yb} | {f(q[0])} {f(q[1])} | {on_a} | {on_b}")
                                truth[name] = {**ref, "t0": t0, "rel": rel, "off": off, "ln": ln,
                                               "right": right, "left": [left_a, left_b]}
    open(cases, "w").write("\n".join(lines) + "\n")
    json.dump(truth, open(truth_path, "w"))


def tiny(cases, truth_path):
    """A corner whose first edge is an arc of a circle a few eps in radius,
    which touches the other face's straight edge at the point: the corner is
    rounded within the band, and its edge's direction at the point is not the
    way that the face leaves it."""
    truth, lines = {}, []
    span = 0.01
    for r in (0.4, 1.5, 3.0, 6.0, 12.0, 20.0, 40.0, 100.0, 1000.0):
        for sweep in (60, 90, 150):
            for first in (30, 80, 140):
                for mode in ("thru", "right", "left"):
                    for above in (False, True):
                        for gap in (0.0, 0.5):
                            rad = r * EPS
                            cy = rad + gap * EPS
                            t0, t1 = -H, -H + math.radians(sweep)
                            p3 = (span * math.cos(math.radians(first)), span * math.sin(math.radians(first)))
                            p4 = (span * math.cos(math.radians(first + 35)), span * math.sin(math.radians(first + 35)))
                            yb = f"C 0.0 {f(cy)} {f(rad)} {f(t0)} {f(t1)} S {f(p3[0])} {f(p3[1])} S {f(p4[0])} {f(p4[1])} S 0.0 {f(gap * EPS)}"
                            right = mode != "left"
                            xa, on_a, _ = face(Flat(), 0.0, right, span, above == right, math.radians(90), mode == "thru")
                            q = (0.0, gap * EPS)
                            ref = reference(xa, yb, q, 0.6 * span, 3000 * EPS)
                            if ref is None:
                                continue
                            name = f"tiny{len(lines)}"
                            lines.append(f"F {name} | {xa} | {yb} | {f(q[0])} {f(q[1])} | {on_a} | V0")
                            truth[name] = {**ref, "r": r, "sweep": sweep, "first": first, "mode": mode,
                                           "above": above, "gap": gap}
    open(cases, "w").write("\n".join(lines) + "\n")
    json.dump(truth, open(truth_path, "w"))


def main(seed, count, cases, truth_path):
    rng = random.Random(seed)
    np.random.seed(seed)
    truth, lines = {}, []
    tries = 0
    while len(lines) < count and tries < 50 * count:
        tries += 1
        made = pose(rng)
        if made is None:
            continue
        name = f"se{seed}n{len(lines)}"
        lines.append(f"F {name} | {made[0]}")
        truth[name] = made[1]
    open(cases, "w").write("\n".join(lines) + "\n")
    json.dump(truth, open(truth_path, "w"))


if __name__ == "__main__":
    if sys.argv[1] == "osc":
        osculating(sys.argv[2], sys.argv[3])
        sys.exit()
    if sys.argv[1] == "tiny":
        tiny(sys.argv[2], sys.argv[3])
        sys.exit()
    main(int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4])
