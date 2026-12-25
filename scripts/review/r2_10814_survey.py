#!/usr/bin/env python3
"""Review probe for PR 10814 (reviewer R2): cases and reference answers.

`gen <seed> <count> <cases> <truth>` writes random pairs of plane faces whose
boundaries touch, cross shallowly or cross again beside a touch, one or both
stopping at the point asked, for the runner
`census::arc_interiors::review_10814_r2_probe`. `cmp <truth> <out>` compares
what the runner printed with the reference.

The reference is geometric and shares nothing with the kernel: each face is a
closed loop of exact pieces, a point is inside by ray casting against them, and
two faces share material near the point where, on circles about it of radii
from 30 to 3000 times the reach of the band along the curves, some point lies
inside both by 20 eps or more. Where that differs between the radii the case
has no reference answer.
"""
import json
import math
import os
import random
import sys

import numpy as np

EPS = float(os.environ.get("CAD_TOLERANCE_EPS", "1e-9"))
TAU = 2 * math.pi


def nums(*xs):
    return " ".join(repr(float(x)) for x in xs)


def rot(v, a):
    c, s = math.cos(a), math.sin(a)
    return np.array([c * v[0] - s * v[1], s * v[0] + c * v[1]])


class Line:
    kind = "L"

    def __init__(self, p, d):
        self.p, self.d = np.array(p, float), np.array(d, float) / np.hypot(*d)

    def pt(self, t):
        return self.p + self.d * t

    def tan(self, t):
        return self.d

    def implicit(self, pts):
        w = pts - self.p
        return self.d[0] * w[..., 1] - self.d[1] * w[..., 0]

    def param(self, pts):
        return (pts - self.p) @ self.d

    def rotated(self, about, a):
        return Line(about + rot(self.p - about, a), rot(self.d, a)), 0.0

    def spec(self):
        return "L " + nums(self.p[0], self.p[1], self.d[0], self.d[1])


class Conic:
    """An ellipse (a circle where a == b): centre, semi-axes, the major's angle."""

    def __init__(self, c, a, b, r=0.0):
        self.c, self.a, self.b, self.r = np.array(c, float), a, b, r
        self.kind = "C" if a == b else "E"

    def pt(self, t):
        return self.c + rot((self.a * math.cos(t), self.b * math.sin(t)), self.r)

    def tan(self, t):
        v = rot((-self.a * math.sin(t), self.b * math.cos(t)), self.r)
        return v / np.hypot(*v)

    def local(self, pts):
        w = pts - self.c
        c, s = math.cos(self.r), math.sin(self.r)
        return c * w[..., 0] + s * w[..., 1], -s * w[..., 0] + c * w[..., 1]

    def implicit(self, pts):
        """A signed distance, exact for a circle and first order for an ellipse."""
        x, y = self.local(pts)
        if self.a == self.b:
            return np.hypot(x, y) - self.a
        f = (x / self.a) ** 2 + (y / self.b) ** 2 - 1
        g = 2 * np.hypot(x / self.a**2, y / self.b**2)
        return f / np.maximum(g, 1e-300)

    def param(self, pts):
        x, y = self.local(pts)
        return np.arctan2(y / self.b, x / self.a)

    def rotated(self, about, a):
        """The curve turned by `a` about a point, and what that adds to a parameter."""
        c = about + rot(self.c - about, a)
        if self.a == self.b:
            return Conic(c, self.a, self.b), a
        return Conic(c, self.a, self.b, self.r + a), 0.0

    def spec(self):
        if self.kind == "C":
            return "C " + nums(self.c[0], self.c[1], self.a)
        return "E " + nums(self.c[0], self.c[1], self.a, self.b, self.r)


def foot(curve, p, near):
    """The parameter of the point of `curve` nearest `p`, from `near`."""
    if curve.kind == "L":
        return float(curve.param(p))
    if curve.kind == "C":
        t = float(curve.param(p))
        return t + TAU * round((near - t) / TAU)
    # A point of the curve is at its own parameter; one beside it is near that.
    t, h = float(curve.param(p)), 1e-4
    off = lambda u: np.hypot(*(curve.pt(u) - p))
    for _ in range(400):
        best = min((t - h, t, t + h), key=off)
        if best == t:
            h *= 0.5
            if h < 1e-16:
                break
        else:
            h *= 1.5
        t = best
    return t + TAU * round((near - t) / TAU)


class Piece:
    """A piece of a loop: a curve from t0 to t1, or a segment."""

    def __init__(self, curve, t0, t1):
        self.curve, self.t0, self.t1 = curve, t0, t1
        self.p0, self.p1 = curve.pt(t0), curve.pt(t1)

    @staticmethod
    def seg(p0, p1):
        p0, p1 = np.array(p0, float), np.array(p1, float)
        return Piece(Line(p0, p1 - p0), 0.0, float(np.hypot(*(p1 - p0))))

    def frac(self, f):
        return self.curve.pt(self.t0 + (self.t1 - self.t0) * f)

    def poly(self):
        f = np.concatenate([[0], np.logspace(-9, -0.31, 40)])
        f = np.concatenate([f, 1 - f[::-1]])
        return np.array([self.frac(x) for x in f])

    def in_range(self, t):
        if self.curve.kind == "L":
            return (t >= min(self.t0, self.t1)) & (t <= max(self.t0, self.t1))
        if self.t1 >= self.t0:
            return np.mod(t - self.t0, TAU) <= self.t1 - self.t0
        return np.mod(self.t0 - t, TAU) <= self.t0 - self.t1

    def dist(self, pts):
        ends = np.minimum(np.hypot(*(pts - self.p0).T), np.hypot(*(pts - self.p1).T))
        on = self.in_range(self.curve.param(pts))
        return np.where(on, np.minimum(np.abs(self.curve.implicit(pts)), ends), ends)

    def crossings(self, pts, d):
        """How many times the ray from each point along `d` crosses the piece."""
        c = self.curve
        if c.kind == "L":
            e = self.p1 - self.p0
            w = self.p0 - pts
            den = d[0] * e[1] - d[1] * e[0]
            s = (w[:, 0] * e[1] - w[:, 1] * e[0]) / den
            u = (w[:, 0] * d[1] - w[:, 1] * d[0]) / den
            return ((s > 0) & (u >= 0) & (u < 1)).astype(int)
        x, y = c.local(pts)
        x, y = x / c.a, y / c.b
        dl = rot(d, -c.r)
        dx, dy = dl[0] / c.a, dl[1] / c.b
        qa, qb, qc = dx * dx + dy * dy, 2 * (x * dx + y * dy), x * x + y * y - 1
        disc = qb * qb - 4 * qa * qc
        count = np.zeros(len(pts), int)
        root = np.sqrt(np.maximum(disc, 0))
        for sign in (-1, 1):
            s = (-qb + sign * root) / (2 * qa)
            t = np.arctan2(y + s * dy, x + s * dx)
            count += ((disc > 0) & (s > 0) & self.in_range(t)).astype(int)
        return count

    def token(self):
        c = self.curve
        if c.kind == "L":
            return "S " + nums(self.p1[0], self.p1[1])
        return f"{c.spec()} {nums(self.t0, self.t1)}"

    def at_radius(self, q, rho):
        """The angles about `q` at which the piece is `rho` from it."""
        near = float(np.clip(foot_frac(self, q), 0, 1))
        off = np.logspace(-9, 0, 60)
        f = np.unique(np.clip(np.concatenate([np.linspace(0, 1, 120), near + off, near - off]), 0, 1))
        h = np.array([np.hypot(*(self.frac(x) - q)) - rho for x in f])
        out = []
        for i in np.nonzero(np.sign(h[:-1]) != np.sign(h[1:]))[0]:
            lo, hi = f[i], f[i + 1]
            for _ in range(60):
                mid = 0.5 * (lo + hi)
                if (np.hypot(*(self.frac(mid) - q)) - rho > 0) == (h[i] > 0):
                    lo = mid
                else:
                    hi = mid
            p = self.frac(lo) - q
            out.append(math.atan2(p[1], p[0]))
        return out


def foot_frac(piece, q):
    c = piece.curve
    t = foot(c, q, 0.5 * (piece.t0 + piece.t1))
    if piece.t1 == piece.t0:
        return 0.0
    if c.kind != "L":
        # The copy of the foot nearest the piece.
        mid = 0.5 * (piece.t0 + piece.t1)
        t += TAU * round((mid - t) / TAU)
    return (t - piece.t0) / (piece.t1 - piece.t0)


RAY = np.array([math.cos(0.7371), math.sin(0.7371)])


def inside(loop, pts):
    return sum(p.crossings(pts, RAY) for p in loop) % 2 == 1


def dist(loop, pts):
    return np.min([p.dist(pts) for p in loop], axis=0)


def simple(loop):
    """Whether the loop is closed, simple and counterclockwise."""
    polys = [p.poly() for p in loop]
    for i, p in enumerate(loop):
        if np.hypot(*(p.p1 - loop[(i + 1) % len(loop)].p0)) > 1e-11:
            return False
    pts = np.concatenate([p[:-1] for p in polys])
    n = len(pts)
    nxt = np.roll(pts, -1, axis=0)
    area = 0.5 * np.sum(pts[:, 0] * nxt[:, 1] - nxt[:, 0] * pts[:, 1])
    if area <= 1e-6:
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


def share(loop_a, loop_b, q, rho):
    """The most that a point `rho` from `q` lies inside both faces by, and inside
    the first and outside the second; -1 where none does."""
    angles = [a for p in loop_a + loop_b for a in p.at_radius(q, rho)]
    angles = np.sort(np.mod(np.array(angles + list(np.linspace(0, TAU, 64, endpoint=False))), TAU))
    mids = 0.5 * (angles + np.roll(angles, -1))
    mids[-1] += math.pi
    pts = q + rho * np.stack([np.cos(mids), np.sin(mids)], axis=1)
    in_a, in_b = inside(loop_a, pts), inside(loop_b, pts)
    clear = np.minimum(dist(loop_a, pts), dist(loop_b, pts))
    both = np.where(in_a & in_b, clear, -1.0)
    past = np.where(in_a & ~in_b, clear, -1.0)
    tsap = np.where(in_b & ~in_a, clear, -1.0)
    return float(both.max()), float(past.max()), float(tsap.max())


def verdict(margins):
    """Shared at every radius, by 20 eps from the sixth on (30 reaches); apart
    at every one; or no answer. The first five radii are 1 to 10 reaches: a
    crossing that near the point is the kernel's to resolve, and not this
    reference's."""
    if all(m > 0 for m in margins) and all(m > 20 * EPS for m in margins[5:]):
        return True
    if all(m < 0 for m in margins):
        return False
    return None


def anywhere_false(far):
    return all(m[0] < 0 for m in far)


def clearance(loop, q):
    """How near the point the loop comes, past the pieces that run by it."""
    out = math.inf
    for p in loop:
        off = lambda x: np.hypot(*(p.frac(x) - q))
        f = np.linspace(0, 1, 200)
        d = np.array([off(x) for x in f])
        i = int(d.argmin())
        lo, hi = f[max(i - 1, 0)], f[min(i + 1, len(f) - 1)]
        for _ in range(80):
            a, b = lo + (hi - lo) / 3, hi - (hi - lo) / 3
            lo, hi = (lo, b) if off(a) < off(b) else (a, hi)
        near = off(0.5 * (lo + hi))
        if near > 5 * EPS:
            out = min(out, near)
    return out


def truths(loop_a, loop_b, q, reach, extent):
    extent = min(extent, 6 * min(clearance(loop_a, q), clearance(loop_b, q)))
    local = [reach * k for k in (1, 2, 3, 5, 10, 30, 100, 300, 1000, 3000) if reach * k < extent / 6]
    if len(local) < 7:
        return None
    wide = list(np.geomspace(30 * reach, 3 * extent, 48))
    near = [share(loop_a, loop_b, q, rho) for rho in local]
    far = [share(loop_a, loop_b, q, rho) for rho in wide]
    # Material shared nearer the point than the first radius, deeper than a
    # kiss within the band can be: no "apart" is said over it.
    under = [share(loop_a, loop_b, q, rho) for rho in np.geomspace(10 * EPS, 30 * reach, 40)]
    deep = [max(m[i] for m in under) > 0.5 * EPS for i in range(3)]

    def verdict_under(i):
        said = verdict([m[i] for m in near])
        return None if (said is False and deep[i]) else said

    if anywhere_false(far) and deep[0]:
        far = far + [(1.0, 0, 0)]
    anywhere = True if any(m[0] > 100 * EPS for m in far) else (False if all(m[0] < 0 for m in far) else None)
    return {
        "same": verdict_under(0),
        "opposite_ab": verdict_under(1),
        "opposite_ba": verdict_under(2),
        "faces": anywhere,
    }


def parse_loop(text):
    tok = text.split()
    raw, i = [], 0
    while i < len(tok):
        n = {"C": 5, "E": 7, "S": 2}[tok[i]]
        raw.append((tok[i], [float(x) for x in tok[i + 1 : i + 1 + n]]))
        i += n + 1
    curves = []
    for kind, v in raw:
        if kind == "C":
            curves.append(Piece(Conic(v[:2], v[2], v[2]), v[3], v[4]))
        elif kind == "E":
            curves.append(Piece(Conic(v[:2], v[2], v[3], v[4]), v[5], v[6]))
        else:
            curves.append(None)
    n, out = len(raw), []
    for i, (kind, v) in enumerate(raw):
        if curves[i] is not None:
            out.append(curves[i])
            continue
        prev, nxt = curves[i - 1], curves[(i + 1) % n]
        start = prev.p1 if prev is not None else np.array(raw[i - 1][1])
        end = nxt.p0 if nxt is not None else np.array(v)
        out.append(Piece.seg(start, end))
    return out


def parse_case(line):
    part = [x.strip() for x in line.split("|")]
    q = np.array([float(x) for x in part[3].split()])
    return parse_loop(part[1]), parse_loop(part[2]), q, part[4], part[5]


# ---- The poses.


def carrier(rng, kind, up, y0):
    """A curve through `(0, y0)` along `x` there, bending up or down: the curve,
    the touch's parameter, and whether the parameter rises along `x`."""
    if kind == "L":
        return Line((0.0, y0), (1.0, 0.0)), 0.0, True
    if kind == "C":
        r = math.exp(rng.uniform(math.log(0.03), math.log(3.0)))
        c = Conic((0.0, y0 + (r if up else -r)), r, r)
        return (c, -0.5 * math.pi, True) if up else (c, 0.5 * math.pi, False)
    a = math.exp(rng.uniform(math.log(0.05), math.log(2.0)))
    b = a * rng.uniform(0.2, 0.95)
    at = rng.choice([0.0, 0.5 * math.pi, math.pi, rng.uniform(0, TAU), rng.uniform(0, TAU)])
    t = (-a * math.sin(at), b * math.cos(at))
    turn = -math.atan2(t[1], t[0]) + (0.0 if up else math.pi)
    e = Conic((0.0, 0.0), a, b, turn)
    e.c = np.array([0.0, y0]) - (e.pt(at) - e.c)
    return e, at, up


def band_reach(p, q, tq, rising, limit):
    """How far either way along `q` from `tq` it stays within `limit` of `p`,
    as parameters of `q` along `x` rising."""
    out = []
    for way in (-1, 1):
        step = way * (1 if rising else -1)
        gap = lambda h: abs(float(p.implicit(q.pt(tq + step * h)))) - limit
        if gap(0.0) > 0:
            return None
        h = 1e-7
        while gap(h) <= 0:
            h *= 2
            if h > 0.5:
                return None
        lo, hi = 0.5 * h, h
        if gap(lo) > 0:
            lo = 0.0
        for _ in range(60):
            mid = 0.5 * (lo + hi)
            lo, hi = (mid, hi) if gap(mid) <= 0 else (lo, mid)
        out.append(lo)
    return out


def angle_of(v):
    return math.atan2(v[1], v[0])


def unit(a):
    return np.array([math.cos(a), math.sin(a)])


def pick_angle(rng):
    k = rng.random()
    if k < 0.3:
        return math.exp(rng.uniform(math.log(1e-5), math.log(0.3)))
    if k < 0.45:
        return math.pi + rng.choice([-1, 1]) * math.exp(rng.uniform(math.log(1e-6), math.log(0.3)))
    if k < 0.6:
        return TAU - math.exp(rng.uniform(math.log(1e-5), math.log(0.3)))
    return rng.uniform(0.05, TAU - 0.05)


def face(rng, curve, tq, rising, up, mode, scale):
    """A face whose boundary runs along `curve` by its parameter `tq`, its
    material above the curve there or below, with where the point is on it."""
    # Material to the left: along x for one above.
    step = (1 if rising else -1) * (1 if up else -1)
    reach = lambda: rng.uniform(0.15, 1.1) * (scale if curve.kind == "L" else 1.0)
    for _ in range(30):
        if mode == "thru":
            edge = Piece(curve, tq - step * reach(), tq + step * reach())
            if rng.random() < 0.5 and curve.kind != "L":
                loop = [edge, Piece.seg(edge.p1, edge.p0)]
            else:
                w = curve.pt(tq) + np.array([rng.uniform(-0.3, 0.3), (1 if up else -1) * rng.uniform(0.3, 1.5)]) * scale
                loop = [edge, Piece.seg(edge.p1, w), Piece.seg(w, edge.p0)]
            on = "E0"
        else:
            alpha = pick_angle(rng)
            q = curve.pt(tq)
            leaves = mode in ("from", "joint_from")
            edge = Piece(curve, tq, tq + step * reach()) if leaves else Piece(curve, tq - step * reach(), tq)
            along = curve.tan(tq) * step
            # The other bound's direction out of the point.
            other = angle_of(along) + alpha if leaves else angle_of(-along) - alpha
            if mode in ("from", "to"):
                w = q + unit(other) * rng.uniform(0.2, 0.9) * scale
                if leaves:
                    loop = [edge, Piece.seg(edge.p1, w), Piece.seg(w, q)]
                else:
                    loop = [edge, Piece.seg(q, w), Piece.seg(w, edge.p0)]
            else:
                # A second arc through the point, leaving along `other`.
                r = math.exp(rng.uniform(math.log(0.05), math.log(2.0)))
                left = rng.random() < 0.5
                centre = q + unit(other + (0.5 if left else -0.5) * math.pi) * r
                arc = Conic(centre, r, r)
                t0 = angle_of(q - centre)
                span = rng.uniform(0.15, 1.1) * (1 if left else -1)
                if leaves:
                    second = Piece(arc, t0 + span, t0)
                    loop = [second, edge, Piece.seg(edge.p1, second.p0)]
                else:
                    second = Piece(arc, t0, t0 + span)
                    loop = [edge, second, Piece.seg(second.p1, edge.p0)]
            on = "V0" if mode == "from" else "V1"
        if simple(loop):
            return loop, on
    return None


def pose(rng):
    kinds = ["L", "C", "E"]
    ka, kb = rng.choice(kinds), rng.choice(kinds)
    if ka == "L" and kb == "L":
        kb = "C"
    up_a, up_b = rng.random() < 0.5, rng.random() < 0.5
    family = rng.choices(["touch", "cross"], [0.8, 0.2])[0]
    gap = rng.choice([0.0, 0.0, 0.5, -0.5, 0.85, -0.85]) * EPS if family == "touch" else 0.0
    bend_p = rng.random() < 0.5
    bend_q = rng.random() < 0.5
    p, tp, rise_p = carrier(rng, ka, bend_p, 0.0)
    q, tq, rise_q = carrier(rng, kb, bend_q, gap)
    reach = band_reach(p, q, tq, rise_q, 0.9 * EPS)
    if reach is None:
        return None
    width = max(reach)
    if not (1e-6 < width < 3e-3):
        return None
    tilt = 0.0
    if family == "cross":
        tilt = rng.choice([-1, 1]) * math.exp(rng.uniform(math.log(1e-7), math.log(0.5)))
        q, shift = q.rotated(q.pt(tq), tilt)
        tq += shift
        at = tq
    else:
        s = rng.choice([-1.0, 1.0, 0.0, rng.uniform(-1, 1), rng.uniform(-1, 1)])
        at = tq + (1 if rise_q else -1) * s * (reach[1] if s > 0 else reach[0])
    point = q.pt(at)
    modes = ["thru", "from", "to", "joint_from", "joint_to"]
    mode_b = rng.choices(modes, [0.25, 0.25, 0.25, 0.125, 0.125])[0]
    mode_a = rng.choices(modes, [0.5, 0.15, 0.15, 0.1, 0.1])[0]
    scale = 1.0
    made_b = face(rng, q, at, rise_q, up_b, mode_b, scale)
    made_a = face(rng, p, foot(p, point, tp), rise_p, up_a, mode_a, scale)
    if made_a is None or made_b is None:
        return None
    (loop_a, on_a), (loop_b, on_b) = made_a, made_b
    extent = min(np.hypot(*(x.p1 - x.p0)) for x in loop_a + loop_b)
    line = " | ".join(
        [
            " ".join(x.token() for x in loop_a),
            " ".join(x.token() for x in loop_b),
            nums(point[0], point[1]),
            on_a,
            on_b,
        ]
    )
    read_a, read_b, read_q, _, _ = parse_case("F x | " + line)
    if min(clearance(read_a, read_q), clearance(read_b, read_q)) < 0.02:
        return None
    truth = truths(read_a, read_b, read_q, width, extent)
    if truth is None:
        return None
    truth.update(
        family=family, kinds=ka + kb, modes=[mode_a, mode_b], gap=gap / EPS, tilt=tilt, width=width,
        ups=[up_a, up_b],
    )
    return line, truth


def gen(seed, count, cases, truth_path):
    rng = random.Random(seed)
    np.random.seed(seed)
    truth, lines = {}, []
    while len(lines) < count:
        made = pose(rng)
        if made is None:
            continue
        name = f"s{seed}n{len(lines)}"
        lines.append(f"F {name} | {made[0]}")
        truth[name] = made[1]
    open(cases, "w").write("\n".join(lines) + "\n")
    json.dump(truth, open(truth_path, "w"))


def retruth(cases, old_path, new_path):
    """The reference answers again, for the cases as written."""
    old = json.load(open(old_path))
    new = {}
    for line in open(cases):
        name = line.split()[1]
        la, lb, q, _, _ = parse_case(line)
        extent = min(np.hypot(*(x.p1 - x.p0)) for x in la + lb)
        t = truths(la, lb, q, old[name]["width"], extent)
        if t is None:
            t = {"same": None, "opposite_ab": None, "opposite_ba": None, "faces": None}
        new[name] = {**old[name], **t}
    json.dump(new, open(new_path, "w"))


READERS = {
    "coness": "same", "coneso": "opposite", "meets": "same", "clos": "same",
    "faces": "faces", "arcs": "faces", "tangs": "same", "tango": "opposite",
}


def cmp(truth_path, out_path, verbose=True):
    truth = json.load(open(truth_path))
    tally = {}
    wrong = []
    for line in open(out_path):
        tok = line.split()
        if tok[0] != "F":
            continue
        name = tok[1]
        if tok[2] == "PANIC":
            tally[("build", "panic")] = tally.get(("build", "panic"), 0) + 1
            continue
        want = truth[name]
        for item in tok[2:]:
            key, said = item.split("=", 1)
            reader, order = key.split("_")
            ref = READERS[reader]
            ref = want[ref + "_" + order if ref == "opposite" else ref]
            if ref is None:
                kind = "noref"
            elif said.startswith("U"):
                kind = "unread"
            elif (said == "T") == ref:
                kind = "right"
            elif reader in ("faces", "arcs") and said == "F":
                # The search may miss material; only a false witness is wrong.
                kind = "missed"
            else:
                kind = "WRONG"
            tally[(reader, kind)] = tally.get((reader, kind), 0) + 1
            if kind == "WRONG" and not reader.startswith("tang"):
                wrong.append((name, key, said, ref, want))
    readers = sorted({k[0] for k in tally})
    kinds = ["right", "WRONG", "unread", "missed", "noref", "panic"]
    print(f"{'reader':8}" + "".join(f"{k:>8}" for k in kinds))
    for r in readers:
        print(f"{r:8}" + "".join(f"{tally.get((r, k), 0):>8}" for k in kinds))
    if verbose:
        for w in wrong[:60]:
            print("WRONG", w)
    return wrong


if __name__ == "__main__":
    if sys.argv[1] == "retruth":
        retruth(sys.argv[2], sys.argv[3], sys.argv[4])
    elif sys.argv[1] == "gen":
        gen(int(sys.argv[2]), int(sys.argv[3]), sys.argv[4], sys.argv[5])
    else:
        cmp(sys.argv[2], sys.argv[3])
