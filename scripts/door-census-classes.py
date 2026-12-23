#!/usr/bin/env python3
"""Class what the door meter's census refused.

    python3 scripts/door-census-classes.py <records>/<crate>.tsv --out <dir>

Reads the table `scripts/door-tier3-meter.py` wrote and the refused bodies
beside it (`<crate>.bodies/`), and writes `<crate>.results.tsv` (one row per
refused result) and `<crate>.face-pairs.tsv` (one row per undecidable face
pair of it).

What the KERNEL said is copied: the finding, the surface kinds, the records
between the two solids, the point keys they share. What the two faces DO is
this script's own numeric reading of the dumped body, not a verdict: it
samples both faces' boundaries and interiors, walks each sample down to the
other's carrier, and calls the pair meeting where the two come within
TOUCH of each other. It reads planes, cylinders, cones, spheres and tori
bounded by lines, circles and ellipses; anything else reads `unread`.
"""

import argparse
import json
import multiprocessing
import os
import re
from collections import Counter, defaultdict

# One BLAS thread a worker: the arrays are small, and the pool is the
# parallelism.
os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")

import numpy as np  # noqa: E402  (after the thread count it reads)

TOUCH = 1e-8  # two faces this near meet: the default run's escalation band
EDGE = 1e-7  # how near a face's boundary counts as on it (relative)
SAGITTA = 3e-5  # how near one the sampled boundary's parity is not read (relative)
CITED = 5e-4  # how near a record's two cells a meeting's point is the record's (relative)
MERGE = 2e-3  # points this near are one point of the meeting (relative)
FINE = 720  # samples along an edge
GRID = 24  # samples a side across a face's interior


# An interval's rendering, read at its midpoint.
BRACKET = re.compile(r"Interval\(DInterval \{ lo: (\S+), hi: (\S+), dec: \w+ \}\)")


def nums(text, name):
    m = re.search(name + r": \w+ \{ x: (\S+), y: (\S+), z: (\S+) \}", text)
    return np.array([float(g) for g in m.groups()]) if m else None


def scalar(text, name):
    m = re.search(name + r": (?:\w+\()?(-?[\d.e+-]+)", text)
    return float(m.group(1)) if m else None


def unit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


class Edge:
    def __init__(self, raw):
        self.key = raw["key"]
        self.kind = raw["kind"].removeprefix("Some(").removesuffix(")")
        self.ends, self.turn = raw["ends"], None
        s = np.array(raw["samples"], dtype=float)
        k = np.linspace(0, 1, FINE + 1)
        old = np.linspace(0, 1, len(s))
        if self.kind == "Line":
            self.pts = s[0] + (s[-1] - s[0]) * k[:, None]
        elif self.kind in ("Circle", "Ellipse"):
            t0, t1 = raw["params"]
            basis = lambda t: np.stack([np.ones_like(t), np.cos(t), np.sin(t)], 1)
            fit, *_ = np.linalg.lstsq(basis(t0 + (t1 - t0) * old), s, rcond=None)
            self.pts = basis(t0 + (t1 - t0) * k) @ fit
        else:
            self.pts = np.stack([np.interp(k, old, s[:, i]) for i in range(3)], 1)

    def dist(self, p):
        a, b = self.pts[:-1], self.pts[1:]
        d = b - a
        w = np.clip(
            np.einsum("ij,ij->i", p - a, d) / np.maximum(np.einsum("ij,ij->i", d, d), 1e-300), 0, 1
        )
        far = np.linalg.norm(a + d * w[:, None] - p, axis=1)
        i = int(far.argmin())
        if self.kind == "Line":
            return float(far[i])
        lo, hi = max(i - 1.0, 0.0), min(i + 2.0, FINE)
        for _ in range(45):
            m1, m2 = lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618
            d1, d2 = (np.linalg.norm(bend(self, m) - p) for m in (m1, m2))
            lo, hi = (lo, m2) if d1 < d2 else (m1, hi)
        return float(np.linalg.norm(bend(self, (lo + hi) / 2) - p))


class Face:
    def __init__(self, raw, edges):
        self.key, self.solid = raw["key"], raw["solid"]
        self.kind = raw["kind"].removeprefix("Some(").removesuffix(")")
        self.along = "true" in raw["sense"]
        text = BRACKET.sub(lambda m: str((float(m[1]) + float(m[2])) / 2), raw["surface"])
        self.readable = self.kind in ("Plane", "Cylinder", "Cone", "Sphere", "Torus")
        if self.readable:
            self.o, self.a, self.u = (nums(text, n) for n in ("origin", "axis", "u_ref"))
            if self.o is None or self.a is None or self.u is None:
                self.readable = False
                self.o = self.a = self.u = np.zeros(3)
            self.w = np.cross(self.a, self.u)
            self.r = scalar(text, "radius")
            self.half = scalar(text, "half_angle")
            self.major = scalar(text, r"major(?:_radius)?")
            self.minor = scalar(text, r"minor(?:_radius)?")
            if self.kind == "Torus" and None in (self.major, self.minor):
                self.readable = False
        self.loops = [
            [(edges[e], v) for e, v in loop if e] for loop in raw["loops"] if loop is not None
        ]
        halves = [h for loop in self.loops for h in loop]
        seen = Counter(e.key for e, _ in halves)
        self.edges = list({e.key: e for e, _ in halves}.values())
        self.seams = [e for e in self.edges if seen[e.key] > 1]
        self.rim = [(e, v) for e, v in halves if seen[e.key] == 1]
        self.verts = {v for _, v in halves}
        self.arc = any(e.kind != "Line" for e in self.edges)
        pts = [e.pts for e in self.edges]
        self.cloud = np.concatenate(pts) if pts else np.zeros((0, 3))
        self.size = float(np.ptp(self.cloud, axis=0).max()) if len(self.cloud) else 1.0
        if self.r:
            self.size = max(self.size, self.r)
        self.pts, self.across = None, {}

    def label(self):
        return self.kind + ("+arc" if self.kind == "Plane" and self.arc else "")

    def gap(self, p):
        """Signed distance to the carrier and its gradient, over rows of p."""
        d = p - self.o
        h = d @ self.a
        if self.kind == "Plane":
            return h, np.broadcast_to(self.a, p.shape)
        if self.kind == "Sphere":
            n = np.linalg.norm(d, axis=1)
            return n - self.r, d / np.maximum(n, 1e-300)[:, None]
        radial = d - h[:, None] * self.a
        rho = np.linalg.norm(radial, axis=1)
        e = radial / np.maximum(rho, 1e-300)[:, None]
        if self.kind == "Cylinder":
            return rho - self.r, e
        if self.kind == "Cone":
            s, c = np.sin(self.half), np.cos(self.half)
            side = np.where(h < 0, -1.0, 1.0)
            return rho * c - np.abs(h) * s, e * c - (side * s)[:, None] * self.a
        x = rho - self.major
        n = np.hypot(x, h)
        grad = (x[:, None] * e + h[:, None] * self.a) / np.maximum(n, 1e-300)[:, None]
        return n - self.minor, grad

    def foot(self, p):
        for _ in range(3):
            g, n = self.gap(p)
            p = p - g[:, None] * n
        return p

    def chart(self, p):
        d = p - self.o
        if self.kind == "Plane":
            return d @ self.u, d @ self.w
        return np.arctan2(d @ self.w, d @ self.u), d @ self.a

    def holds(self, p):
        """Whether each row of p, on the carrier, lies in the closed face."""
        if not self.rim:
            return np.ones(len(p), bool)
        on, near = self.on_rim(p)
        if self.kind in ("Plane", "Cylinder", "Cone"):
            # Slanted, so no ray runs along an edge or grazes an arc's own extreme.
            slant = 0.21371 if self.kind == "Plane" else 0.21371 / self.size
            u, v = self.chart(p)
            u = u + slant * v
            odd = np.zeros(len(p), bool)
            for e, _ in self.rim:
                eu, ev = self.chart(e.pts)
                if self.kind != "Plane":
                    eu = np.unwrap(eu)
                eu = eu + slant * ev
                a, b, va, vb = eu[:-1], eu[1:], ev[:-1], ev[1:]
                for turn in (0,) if self.kind == "Plane" else 2 * np.pi * np.arange(-3, 4):
                    x = u[:, None] + turn
                    hit = (a <= x) != (b <= x)
                    with np.errstate(divide="ignore", invalid="ignore"):
                        y = va + (vb - va) * (x - a) / (b - a)
                    odd ^= (np.where(hit, y, -np.inf) > v[:, None]).sum(1) % 2 == 1
            return on | (odd & ~near)
        return on | (np.array([self.side(q) for q in p], bool) & ~near)

    def on_rim(self, p):
        """Whether each row of p is on the boundary, seams aside, and
        whether it is too near it for the samples to say which side."""
        on, close = np.zeros(len(p), bool), np.zeros(len(p), bool)
        for e, _ in self.rim:
            step = 2 * np.linalg.norm(np.diff(e.pts, axis=0), axis=1).max() + SAGITTA * self.size
            lo, hi = e.pts.min(0) - step, e.pts.max(0) + step
            for i in np.flatnonzero(~on & ((p >= lo) & (p <= hi)).all(1)):
                far = e.dist(p[i])
                on[i] = far < EDGE * self.size
                close[i] |= far < SAGITTA * self.size
        return on, close

    def beside(self, e):
        """A point of the face off its closed rim edge e: a seam's middle,
        or, for a cap with no seam, behind the plane that closes it (read
        as a convex edge, which every such cap in the corpora is)."""
        if self.seams:
            return self.seams[0].pts[FINE // 2]
        other = self.across.get(e.key)
        if other is None or other.kind != "Plane":
            return None
        c = e.pts.mean(0) - other.a * (1 if other.along else -1) * 1e-2 * self.size
        return self.foot((e.pts[0] + (c - e.pts.mean(0)))[None])[0]

    def side(self, q):
        """The nearest boundary segment's side: a face lies left of its walk."""
        best = (np.inf, 0.0, False)
        for e, start in self.rim:
            a, b = e.pts[:-1], e.pts[1:]
            d = b - a
            w = np.clip(np.einsum("ij,ij->i", q - a, d) / np.einsum("ij,ij->i", d, d), 0, 1)
            off = q - (a + d * w[:, None])
            dist = np.linalg.norm(off, axis=1)
            i = int(dist.argmin())
            n = self.gap(a[i : i + 1])[1][0]
            left = float(np.cross(n, d[i]) @ off[i]) / np.linalg.norm(d[i])
            if e.ends[0] == e.ends[1]:
                m = self.beside(e)
                if m is None:
                    return False
                j = int(np.linalg.norm(a - m, axis=1).argmin())
                nj = self.gap(a[j : j + 1])[1][0]
                walk = np.sign(float(np.cross(nj, d[j]) @ (m - a[j])))
            else:
                walk = (1 if self.along else -1) * (1 if start == e.ends[0] else -1)
            if (dist[i], -abs(left)) < (best[0], -abs(best[1])):
                best = (dist[i], left, left * walk > 0)
        return best[2]

    def box(self):
        p = np.concatenate([self.cloud, self.inside()])
        return p.min(0), p.max(0)

    def inside(self):
        """Samples across the face's interior."""
        if self.pts is None:
            u, v = self.chart(self.cloud)
            k = (np.arange(GRID) + 0.5) / GRID
            if self.kind == "Plane":
                us = u.min() + np.ptp(u) * k
                vs = v.min() + np.ptp(v) * k
                p = np.array([self.o + self.u * x + self.w * y for x in us for y in vs])
            else:
                us = 2 * np.pi * k - np.pi
                e = [self.u * np.cos(x) + self.w * np.sin(x) for x in us]
                if self.kind == "Cylinder":
                    vs = v.min() + np.ptp(v) * k
                    p = np.array([self.o + r * self.r + self.a * y for r in e for y in vs])
                elif self.kind == "Cone":
                    vs = v.min() + np.ptp(v) * k
                    t = np.tan(self.half)
                    p = np.array([self.o + r * abs(y) * t + self.a * y for r in e for y in vs])
                elif self.kind == "Sphere":
                    vs = np.arcsin(2 * k - 1)
                    p = np.array(
                        [self.o + (r * np.cos(y) + self.a * np.sin(y)) * self.r for r in e for y in vs]
                    )
                else:
                    p = np.array(
                        [
                            self.o
                            + r * (self.major + self.minor * np.cos(y))
                            + self.a * self.minor * np.sin(y)
                            for r in e
                            for y in 2 * np.pi * k
                        ]
                    )
            self.pts = p[self.holds(p)]
        return self.pts


def descend(face, other, p):
    """Walks samples of `face` down |gap to `other`| along `face`."""
    p = p.copy()
    for _ in range(45):
        g, n = other.gap(p)
        _, m = face.gap(p)
        t = n - np.einsum("ij,ij->i", n, m)[:, None] * m
        tt = np.einsum("ij,ij->i", t, t)
        step = np.where(tt > 1e-24, g / np.maximum(tt, 1e-24), 0.0)
        move = t * step[:, None]
        far = np.linalg.norm(move, axis=1)
        cap = 0.25 * face.size
        move *= np.where(far > cap, cap / np.maximum(far, 1e-300), 1.0)[:, None]
        live = np.abs(g) > 1e-13
        p = face.foot(p - move * live[:, None])
    return p


def meeting(a, b):
    """Points of both closed faces, and the least distance seen between them."""
    found, least = [], np.inf
    (alo, ahi), (blo, bhi) = a.box(), b.box()
    gap = float(np.linalg.norm(np.maximum(0, np.maximum(blo - ahi, alo - bhi))))
    if gap > 0.02 * max(a.size, b.size):  # sampled boxes this far apart do not meet
        return np.zeros((0, 3)), gap
    for x, y in ((a, b), (b, a)):
        for e in x.edges:
            g = np.abs(y.gap(e.pts)[0])
            step = np.linalg.norm(np.diff(e.pts, axis=0), axis=1).max()
            low = np.flatnonzero(
                (g <= np.r_[np.inf, g[:-1]]) & (g <= np.r_[g[1:], np.inf])
            )
            for i in low if len(low) < 60 else low[:: len(low) // 60]:
                p = e.pts[i]
                if 1e-13 < g[i] < 2 * step:  # the crossing or dip between samples
                    p = dip(e, i, y)
                q = y.foot(p[None])
                d = float(np.linalg.norm(q[0] - p))
                # A foot from the carrier's own axis or centre is no foot.
                if abs(y.gap(q)[0][0]) < TOUCH and y.holds(q)[0]:
                    least = min(least, d)
                    if d < TOUCH:
                        found.append(p)
        inner = x.inside()
        if len(inner):
            p = descend(x, y, inner)
            p = p[(np.abs(y.gap(p)[0]) < TOUCH) & (np.abs(x.gap(p)[0]) < TOUCH)]
            if len(p):
                p = thin(p, MERGE * x.size)
                p = p[x.holds(p) & y.holds(y.foot(p))]
                found.extend(p)
                if len(p):
                    least = 0.0
            q = y.foot(inner)
            some = np.linspace(0, len(q) - 1, min(len(q), 250)).astype(int)
            ok = y.holds(q[some])
            if ok.any():
                least = min(least, float(np.linalg.norm(q[some] - inner[some], axis=1)[ok].min()))
    for e in a.edges:  # two edges that meet or pass
        for f in b.edges:
            d = np.linalg.norm(e.pts[::12, None] - f.pts[None, ::12], axis=2)
            i, j = np.unravel_index(int(d.argmin()), d.shape)
            p, near = closest(e, i * 12, f, j * 12)
            least = min(least, near)
            if near < TOUCH:
                found.append(p)
    return np.array(found).reshape(-1, 3), least


def bend(e, s):
    """The edge at the fractional sample s, on its own curve."""
    i = int(np.clip(round(s), 1, FINE - 1))
    x = s - i
    a, b, c = e.pts[i - 1], e.pts[i], e.pts[i + 1]
    if e.kind == "Line":
        return b + (c - a) / 2 * x
    # three equal steps along an ellipse arc fix it: b + sin·… + cos·…
    chord, mid = (c - a) / 2, (a + c) / 2
    m2 = float((mid - b) @ (mid - b))
    if m2 == 0:
        return b + chord * x
    # steps are far below a radian, so the arc's turn per step is read off
    # the whole edge once
    if e.turn is None:
        e.turn = turn(e)
    h = e.turn
    return b + chord * np.sin(h * x) / np.sin(h) + (mid - b) * (1 - np.cos(h * x)) / (1 - np.cos(h))


def turn(e):
    a, b, c, d = (e.pts[i] for i in (0, FINE // 4, FINE // 2, 3 * FINE // 4))
    # p(k-1) + p(k+1) - 2p(k) = -2(1-cos H)(p(k) - centre), differenced
    x, y = (a + c - 2 * b), (b + d - 2 * c)
    k = float((x - y) @ (b - c) / ((b - c) @ (b - c)))
    return float(np.arccos(np.clip(1 + k / 2, -1, 1))) / (FINE // 4)


def dip(e, i, y):
    lo, hi = max(i - 1, 0), min(i + 1, FINE)
    for _ in range(60):
        m1, m2 = lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618
        g1, g2 = (abs(float(y.gap(bend(e, m)[None])[0][0])) for m in (m1, m2))
        lo, hi = (lo, m2) if g1 < g2 else (m1, hi)
    return bend(e, (lo + hi) / 2)


def closest(e, i, f, j):
    s, t, w = float(i), float(j), 12.0
    best = np.linalg.norm(bend(e, s) - bend(f, t))
    while w > 1e-7 and best > 1e-12:
        moved = False
        for ds, dt in ((w, 0), (-w, 0), (0, w), (0, -w), (w, w), (-w, -w), (w, -w), (-w, w)):
            a, b = np.clip(s + ds, 0, FINE), np.clip(t + dt, 0, FINE)
            d = np.linalg.norm(bend(e, a) - bend(f, b))
            if d < best * (1 - 1e-3) - 1e-13:
                s, t, best, moved = a, b, d, True
        if not moved:
            w /= 2
    return bend(e, s), float(best)


def thin(p, step):
    _, keep = np.unique(np.round(p / step).astype(np.int64), axis=0, return_index=True)
    return p[np.sort(keep)]


def shape(p, size):
    """The meeting's shape: apart, point(s), line, circle, curve or patch."""
    if len(p) == 0:
        return "apart"
    kept = []
    for q in p:
        if all(np.linalg.norm(q - k) > 2 * MERGE * size for k in kept):
            kept.append(q)
    k = np.array(kept)
    if len(k) == 1:
        return "point"
    if len(k) <= 4:
        return f"{len(k)} points"
    c = k - k.mean(0)
    _, s, axes = np.linalg.svd(c, full_matrices=False)
    if s[1] < 3e-3 * s[0]:
        return "line"
    if s[2] < 1e-3 * s[0]:
        x, y = c @ axes[0], c @ axes[1]
        m = np.stack([x, y, np.ones_like(x)], 1)
        fit, *_ = np.linalg.lstsq(m, x * x + y * y, rcond=None)
        r = np.sqrt(max(fit[2] + (fit[0] ** 2 + fit[1] ** 2) / 4, 0))
        if np.abs(np.hypot(x - fit[0] / 2, y - fit[1] / 2) - r).max() < 1e-3 * r:
            return "circle"
        return "patch" if patchy(k) else "curves"
    return "patch" if patchy(k) else "curves"


def patchy(k):
    """Whether the points spread in two directions about most of them."""
    d = np.linalg.norm(k[:, None] - k[None], axis=2)
    wide = 0
    for i in range(len(k)):
        near = k[np.argsort(d[i])[:9]]
        s = np.linalg.svd(near - near.mean(0), compute_uv=False)
        wide += s[1] > 0.2 * s[0]
    return wide > len(k) / 2


class Solid:
    def __init__(self, faces):
        self.faces = faces

    def contains(self, p):
        """Ray parity, by the vote of three directions."""
        votes = 0
        for d in RAYS:
            n = 0
            for f in self.faces:
                for t in cuts(f, p, d):
                    if t > 0:
                        n += int(f.holds(f.foot((p + d * t)[None]))[0])
            votes += n % 2
        return votes >= 2


RAYS = unit(np.array([[0.36, 0.48, 0.8017], [-0.71, 0.233, 0.4319], [0.1337, -0.88, 0.291]]))


def cuts(f, p, d):
    o = p - f.o
    if f.kind == "Plane":
        s = d @ f.a
        return [-(o @ f.a) / s] if s else []
    if f.kind in ("Cylinder", "Sphere", "Cone"):
        if f.kind == "Sphere":
            q = (d @ d, 2 * o @ d, o @ o - f.r**2)
        else:
            k = 1.0 if f.kind == "Cylinder" else 1 / np.cos(f.half) ** 2
            da, oa = d @ f.a, o @ f.a
            r = f.r if f.kind == "Cylinder" else 0.0
            q = (d @ d - k * da * da, 2 * (o @ d - k * da * oa), o @ o - k * oa * oa - r * r)
        disc = q[1] ** 2 - 4 * q[0] * q[2]
        if disc <= 0 or q[0] == 0:
            return []
        return [(-q[1] + s * np.sqrt(disc)) / (2 * q[0]) for s in (-1, 1)]
    reach = np.linalg.norm(o) + f.major + 2 * f.minor
    t = np.linspace(0, reach, 4000)
    g = f.gap(p + d * t[:, None])[0]
    i = np.flatnonzero((g[:-1] < 0) != (g[1:] < 0))
    return list(t[i] - g[i] * (t[i + 1] - t[i]) / (g[i + 1] - g[i]))


def buried(a, b, reach):
    """How deep a sample of solid a's skin lies inside solid b, 0 for none."""
    deep = 0.0
    for f in a.faces:
        s = np.concatenate([f.inside()[::11], *(e.pts[:: FINE // 6] for e in f.edges)])
        for p in s:
            near = min(
                (abs(float(g.gap(p[None])[0][0])) for g in b.faces if g.holds(g.foot(p[None]))[0]),
                default=np.inf,
            )
            for g in b.faces:
                near = min(near, *(e.dist(p) for e in g.edges)) if g.edges else near
            if near > max(1e-5 * reach, deep) and b.contains(p):
                deep = near
    return deep


class Body:
    def __init__(self, raw):
        self.edges = {e["key"]: Edge(e) for e in raw["edges"]}
        self.faces = {f["key"]: Face(f, self.edges) for f in raw["faces"]}
        for f in self.faces.values():
            for g in self.faces.values():
                if f is not g:
                    f.across.update({e.key: g for e in g.edges})
        self.at = {v["key"]: np.array(v["at"], dtype=float) for v in raw["vertices"]}
        self.point = {v["key"]: v["point"] for v in raw["vertices"]}
        self.records = raw["records"]
        self.solids = defaultdict(list)
        for f in self.faces.values():
            self.solids[f.solid].append(f)
        self.solids = dict(self.solids)

    def owner(self, cell):
        """The solids a record's cell bounds."""
        kind, key = re.match(r"(\w+)\((.*)\)$", cell).groups()
        faces = self.faces.values()
        if kind == "Face":
            return {self.faces[key].solid}
        if kind == "Edge":
            return {f.solid for f in faces if any(e.key == key for e in f.edges)}
        return {f.solid for f in faces if key in f.verts}

    def off(self, cell, p, size):
        """Whether p lies on the record's cell."""
        kind, key = re.match(r"(\w+)\((.*)\)$", cell).groups()
        if kind == "Vertex":
            return np.linalg.norm(self.at[key] - p) < CITED * size
        if kind == "Edge":
            return self.edges[key].dist(p) < CITED * size
        f = self.faces[key]
        q = f.foot(p[None])
        return np.linalg.norm(q[0] - p) < CITED * size and f.holds(q)[0]

    def between(self, s, t):
        out = []
        for x, y in self.records:
            a, b = self.owner(x), self.owner(y)
            if (s in a and t in b) or (t in a and s in b):
                out.append((x, y))
        return out

    def covered(self, records, p, size):
        """Each point of p on both cells of some record."""
        return np.array(
            [any(self.off(x, q, size) and self.off(y, q, size) for x, y in records) for q in p],
            bool,
        )


def seat(body, sides, p, size):
    """What the meeting lies on, by most of its points: the least cell of
    each side (V, E, F) holding the point, `V=V` where the two vertices
    are one point key."""
    said = Counter()
    for q in p:
        cells, keys = [], []
        for faces in sides:
            v = [v for f in faces for v in f.verts if np.linalg.norm(body.at[v] - q) < CITED * size]
            e = any(e.dist(q) < CITED * size for f in faces for e in f.edges)
            cells.append("V" if v else "E" if e else "F")
            keys.append({body.point[x] for x in v})
        said["V=V" if keys[0] & keys[1] else "-".join(sorted(cells))] += 1
    return said.most_common(1)[0][0] if said else ""


def kinds(records):
    names = Counter("-".join(sorted(c.split("(")[0][0] for c in r)) for r in records)
    return "+".join(f"{n}×{k}" for k, n in sorted(names.items())) or "none"


def finding_kind(text):
    return re.match(r"\w+", text).group()


PAIR = re.compile(r"a: (\w+)\((\w+\(\w+\))\), b: (\w+)\((\w+\(\w+\))\), what: \"(.*?)\", reason")


def read_body(d):
    """The per-pair rows and the solid pairs' readings of one refused body."""
    body = Body(d["body"])
    faces, solids = [], {}
    curved = []
    for text in d["findings"]:
        m = PAIR.search(text) if finding_kind(text) == "CensusUndecidable" else None
        if m and m[1] == "Face":
            curved.append((m[2], m[4]))
        if m and m[1] == "Solid":
            s, t = sorted((f"Some({m[2]})", f"Some({m[4]})"))
            solids[s, t] = solid_pair(body, s, t)
    for a, b in curved:
        s, t = sorted((body.faces[a].solid, body.faces[b].solid))
        if (s, t) not in solids:
            solids[s, t] = solid_pair(body, s, t)
        fa, fb = body.faces[a], body.faces[b]
        sp = solids[s, t]
        names = "|".join(sorted((fa.label(), fb.label())))
        shared = {body.point[v] for v in fa.verts} & {body.point[v] for v in fb.verts}
        if not (fa.readable and fb.readable):
            faces.append((names, "unread", "", "", "", kinds(sp["records"]), len(shared)))
            continue
        p, least = sp["met"][frozenset((a, b))]
        form = shape(p, sp["reach"])
        ok = body.covered(sp["records"], p, sp["reach"])
        cover = "" if len(p) == 0 else "all" if ok.all() else "none" if not ok.any() else "part"
        on = seat(body, ([fa], [fb]), p, sp["reach"])
        faces.append((names, form, on, cover, f"{least:.3g}", kinds(sp["records"]), len(shared)))
    return faces, solids


def read_file(path):
    with open(path, encoding="utf-8") as f:
        d = json.load(f)
    return d["findings"], *read_body(d)


def solid_pair(body, s, t):
    met, every = {}, []
    fs, ft = body.solids[s], body.solids[t]
    reach = min(max(f.size for f in x) for x in (fs, ft))
    for f in fs:
        for g in ft:
            if f.readable and g.readable:
                p, least = meeting(f, g)
                met[frozenset((f.key, g.key))] = (p, least)
                every.append(p)
    p = np.concatenate(every) if every else np.zeros((0, 3))
    p = thin(p, MERGE * reach) if len(p) else p
    records = body.between(s, t)
    shared = {body.point[v] for f in fs for v in f.verts} & {
        body.point[v] for f in ft for v in f.verts
    }
    ok = body.covered(records, p, reach)
    a, b = Solid(fs), Solid(ft)
    whole = all(f.readable for f in fs + ft)
    return {
        "met": met,
        "reach": reach,
        "records": records,
        "shared": len(shared),
        "shape": shape(p, reach),
        "seat": seat(body, (fs, ft), p, reach),
        "unrecorded": shape(p[~ok], reach) if len(p) else "",
        "least": min((v[1] for v in met.values()), default=np.nan),
        "buried": max(buried(a, b, reach), buried(b, a, reach)) if whole else np.nan,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("table")
    parser.add_argument("--out", required=True)
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    crate = os.path.basename(args.table).removesuffix(".tsv")
    bodies = args.table.removesuffix(".tsv") + ".bodies"
    os.makedirs(args.out, exist_ok=True)
    refused = Counter()
    with open(args.table, encoding="utf-8") as f:
        for line in f:
            r = line.rstrip("\n").split("\t")
            if r[11] not in ("-", "ok"):
                refused[r[0], r[1], r[2], r[8], r[9], r[11]] += 1
    names = sorted({k[-1] for k in refused} - {"panicked"})
    with multiprocessing.Pool(args.jobs) as pool:
        paths = [os.path.join(bodies, f"{n}.json") for n in names]
        seen = dict(zip(names, pool.imap(read_file, paths)))
    with (
        open(os.path.join(args.out, f"{crate}.results.tsv"), "w", encoding="utf-8") as results,
        open(os.path.join(args.out, f"{crate}.face-pairs.tsv"), "w", encoding="utf-8") as pairs,
    ):
        results.write(
            "count\ttest\top\tscalar\tsolids\tcontacts\tbody\tfindings\ttouch\tseat\tunrecorded\t"
            "least\tburied\trecords\tshared_points\tother_findings\n"
        )
        pairs.write(
            "count\ttest\top\tscalar\tbody\tkinds\tshape\tseat\trecorded\tleast\trecords\tshared_points\n"
        )
        for (test, op, scalar_name, solids, contacts, name), n in sorted(refused.items()):
            if name == "panicked":
                results.write(f"{n}\t{test}\t{op}\t{scalar_name}\t{solids}\t{contacts}\t{name}\n")
                continue
            findings, faces, sp = seen[name]
            counts = Counter(finding_kind(t) for t in findings)
            other = [t for t in findings if finding_kind(t) != "CensusUndecidable"]
            solid = [m[5] for t in findings if (m := PAIR.search(t)) and m[1] == "Solid"]
            for i, x in enumerate(sp.values() or [None]):
                read = (
                    [""] * 7
                    if x is None
                    else [
                        x["shape"],
                        x["seat"],
                        x["unrecorded"],
                        f"{x['least']:.3g}",
                        f"{x['buried']:.3g}",
                        kinds(x["records"]),
                        str(x["shared"]),
                    ]
                )
                row = [
                    str(n if i == 0 else 0),
                    test,
                    op,
                    scalar_name,
                    solids,
                    contacts,
                    name,
                    "+".join(f"{c}×{k}" for k, c in sorted(counts.items())),
                    *read,
                    " ; ".join(sorted(set(other + solid))),
                ]
                results.write("\t".join(row) + "\n")
            for row in faces:
                cells = map(str, (n, test, op, scalar_name, name, *row))
                pairs.write("\t".join(cells) + "\n")


if __name__ == "__main__":
    main()
