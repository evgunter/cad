"""One division of the turn, for fork 12: three folds and the rule that has none.

Seen along the axis of a turned part, so a rim is a circular arc and the
chord the mesh draws for it is a straight segment inside the arc.  A point
is "past" a segment when it is farther from the axis than the segment is
at the point's own angle; the triangle it makes with the segment is then
wound against the face.  Every red point in the picture is asserted past
its segment below, and the last panel is asserted to have none.

A sketch, not a trace: the numbers are chosen so the lenses are easy to see.

    python draw.py [division.png]
"""
import sys
from pathlib import Path

import matplotlib
import numpy as np

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Polygon

INK = "#1b1f24"
FACE = "#dbe7f5"
BAD = "#b83227"
BAD_FILL = "#f2b8b0"
LINE2 = "#1f6fb5"  # the second colour: a rim's end taken as a line
MUTED = "#5f6875"

R_OUT = 1.00  # the outer rim
R_NODE = 0.95  # the lattice's row of nodes nearest the outer rim
R_INNER = 0.90  # the inner rim that ends (panels 2 and 4)
R_SECOND = 0.95  # the second rim that ends (panel 3)
R_CUT = 0.74  # where the sketch cuts the ring off; not a rim

VIEW = (30.0, 150.0)  # the sector drawn, degrees: cut at two of the coarse rim's chord points
RIM_ANGLES = (-30.0, 30.0, 90.0, 150.0, 210.0)  # the coarse rim: six pieces a turn
LATTICE_ANGLES = (60.0, 120.0)  # the lattice's own lines (0 and 180 are out of view)
END_2 = 80.0  # where the inner rim ends in panels 2 and 4
END_3 = 60.0  # where the second rim ends in panel 3
ONE_DIVISION = (0.0, 30.0, 60.0, END_2, 90.0, 120.0, 150.0, 180.0)  # panel 4: twelve a turn, and the end

XL, YL = (-0.92, 0.92), (0.32, 1.12)
LABEL = 11.0


def pol(rad, deg):
    t = np.radians(deg)
    return rad * np.array([np.cos(t), np.sin(t)])


def past(point, a, b):
    """How far `point` is past segment a-b: its distance from the axis less the
    segment's at the point's angle.  Also where along a-b that angle falls (0..1)."""
    u = point / np.linalg.norm(point)
    t, s = np.linalg.solve(np.c_[u, a - b], a)
    return float(np.linalg.norm(point) - t), float(s)


def must_be_past(what, point, a, b):
    margin, s = past(point, a, b)
    assert 0.0 < s < 1.0, f"{what}: its angle is not strictly inside the segment's span (s={s:.3f})"
    assert margin > 0.02, f"{what}: not clearly past its segment (margin {margin:+.4f})"
    seg = np.linalg.norm(point) - margin
    print(f"{what}: point at {np.linalg.norm(point):.4f} from the axis, segment at {seg:.4f}, past by {margin:.4f}")
    return margin


def on_chord(rad, t0, t1, deg):
    """The point of the chord of radius `rad` from angle t0 to t1 that lies at angle `deg`."""
    d = rad * np.cos(np.radians((t1 - t0) / 2.0)) / np.cos(np.radians(deg - (t0 + t1) / 2.0))
    return pol(d, deg)


def polyline(ax, rad, angles, lw=2.3, dots=True, zorder=4):
    """Chords of radius `rad` through `angles`, cut off at the edge of the view."""
    for t0, t1 in zip(angles[:-1], angles[1:]):
        lo, hi = max(t0, VIEW[0]), min(t1, VIEW[1])
        if lo >= hi:
            continue
        p, q = on_chord(rad, t0, t1, lo), on_chord(rad, t0, t1, hi)
        ax.plot([p[0], q[0]], [p[1], q[1]], color=INK, lw=lw, zorder=zorder, solid_capstyle="round")
    if dots:
        for t in angles:
            if VIEW[0] <= t <= VIEW[1]:
                ax.plot(*pol(rad, t), "o", color=INK, ms=5.5, zorder=zorder + 2)


def arc(ax, rad, a0=VIEW[0], a1=VIEW[1]):
    t = np.linspace(a0, a1, 200)
    xy = np.array([pol(rad, d) for d in t])
    ax.plot(xy[:, 0], xy[:, 1], color=MUTED, lw=1.0, zorder=3)


def lattice_line(ax, deg, color=MUTED, lw=1.0):
    p, q = pol(R_CUT, deg), pol(R_OUT, deg)
    ax.plot([p[0], q[0]], [p[1], q[1]], color=color, lw=lw, ls=(0, (4, 3)), zorder=2)


def node(ax, deg, bad=False):
    ax.plot(*pol(R_NODE, deg), "s", mfc=BAD if bad else MUTED, mec="white", mew=0.8,
            ms=8.0 if bad else 6.5, zorder=8 if bad else 7)


def fold(ax, a, b, c):
    ax.add_patch(Polygon([a, b, c], closed=True, fc=BAD_FILL, ec=BAD, lw=1.0, alpha=0.75, zorder=1))


def bad_dot(ax, p):
    ax.plot(*p, "o", mfc=BAD, mec="white", mew=0.8, ms=8.5, zorder=8)


def label(ax, text, xy, xytext, color=INK, ha="left", va="center", size=LABEL):
    ax.annotate(text, xy=xy, xytext=xytext, fontsize=size, color=color, ha=ha, va=va, linespacing=1.15,
                arrowprops=dict(arrowstyle="-", color=color, lw=0.9, shrinkA=2, shrinkB=3), zorder=9)


def base(ax, title):
    ax.set_aspect("equal")
    ax.set_xlim(*XL)
    ax.set_ylim(*YL)
    ax.axis("off")
    ax.set_title(title, fontsize=13.5, color=INK, loc="left", pad=4, fontweight="bold")
    t = np.linspace(*VIEW, 200)
    outer = np.array([pol(R_OUT, d) for d in t])
    inner = np.array([pol(R_CUT, d) for d in t])
    ax.add_patch(Polygon(np.r_[outer, inner[::-1]], closed=True, fc=FACE, ec="none", zorder=0))
    arc(ax, R_OUT)


# The figure: four panels of the same sector, one above the other.
W, PANEL_W, TITLE_H, FOOT_H, GAP = 6.0, 5.8, 0.36, 0.42, 0.10
PANEL_H = PANEL_W * (YL[1] - YL[0]) / (XL[1] - XL[0])
H = 4 * (PANEL_H + TITLE_H + GAP) + FOOT_H
fig = plt.figure(figsize=(W, H), dpi=200)
fig.patch.set_facecolor("white")
axes = []
for i in range(4):
    top = H - (i * (PANEL_H + TITLE_H + GAP) + TITLE_H + GAP)
    axes.append(fig.add_axes([(W - PANEL_W) / 2 / W, (top - PANEL_H) / H, PANEL_W / W, PANEL_H / H]))

# 1. a lattice line inside a rim chord's span
ax = axes[0]
base(ax, "1. A lattice line inside a rim chord's span")
polyline(ax, R_OUT, RIM_ANGLES)
for deg in LATTICE_ANGLES:
    lattice_line(ax, deg)
    span = next((t0, t1) for t0, t1 in zip(RIM_ANGLES[:-1], RIM_ANGLES[1:]) if t0 < deg < t1)
    a, b = pol(R_OUT, span[0]), pol(R_OUT, span[1])
    must_be_past(f"panel 1, lattice node at {deg:.0f} deg against the rim chord {span[0]:.0f}-{span[1]:.0f}",
                 pol(R_NODE, deg), a, b)
    fold(ax, a, b, pol(R_NODE, deg))
    node(ax, deg, bad=True)
label(ax, "a lattice node,\npast the chord", pol(R_NODE, 60), (0.90, 1.03), color=BAD, ha="right")
label(ax, "the true rim", pol(R_OUT, 110), (-0.90, 1.05), color=MUTED, ha="left")
ax.text(0.0, 1.035, "a chord point", fontsize=LABEL, color=INK, ha="center", va="bottom")
label(ax, "the rim's chord", on_chord(R_OUT, 90, 150, 137), (-0.33, 0.43), color=INK, ha="center")
label(ax, "a lattice line", pol(0.79, 60), (0.27, 0.52), color=MUTED, ha="center")

# 2. a rim's end strictly between two lattice lines
ax = axes[1]
base(ax, "2. A rim's end strictly between two lattice lines")
n0, n1 = (pol(R_NODE, d) for d in LATTICE_ANGLES)
end = pol(R_INNER, END_2)
assert LATTICE_ANGLES[0] < END_2 < LATTICE_ANGLES[1]
must_be_past(f"panel 2, the inner rim's end at {END_2:.0f} deg against the node-node edge", end, n0, n1)
arc(ax, R_INNER, END_2, VIEW[1])
fold(ax, n0, n1, end)
ax.plot([n0[0], n1[0]], [n0[1], n1[1]], color=INK, lw=1.3, zorder=5, solid_capstyle="round")
polyline(ax, R_INNER, (END_2, 120.0, 180.0))  # its other chord points stand on lattice lines
for deg in LATTICE_ANGLES:
    lattice_line(ax, deg)
    node(ax, deg)
bad_dot(ax, end)
label(ax, "the rim's end,\npast the edge", end, (0.90, 1.03), color=BAD, ha="right")
label(ax, "the edge between\ntwo lattice nodes", (n0 + n1) / 2 + np.array([0.20, 0.0]), (0.22, 0.50), color=INK,
      ha="center")
label(ax, "a rim that ends", on_chord(R_INNER, 120, 180, 138), (-0.30, 0.45), color=INK, ha="center")

# 3. a rim's end inside another rim's chord span
ax = axes[2]
base(ax, "3. A rim's end inside another rim's chord span")
a, b = pol(R_OUT, 30), pol(R_OUT, 90)
end = pol(R_SECOND, END_3)
must_be_past(f"panel 3, the second rim's end at {END_3:.0f} deg against the outer rim's chord 30-90", end, a, b)
arc(ax, R_SECOND, END_3, VIEW[1])
fold(ax, a, b, end)
polyline(ax, R_OUT, RIM_ANGLES)
polyline(ax, R_SECOND, (END_3, 90.0, 150.0, 210.0))  # its other chord points stand under the outer rim's
bad_dot(ax, end)
label(ax, "the rim's end,\npast the chord", end, (0.90, 1.03), color=BAD, ha="right")
label(ax, "a second rim,\nwhich ends", on_chord(R_SECOND, 90, 150, 128), (-0.33, 0.47), color=INK, ha="center")
ax.text(0.30, 0.47, "no lattice node\nto take out", fontsize=LABEL, color=MUTED, ha="center", va="center",
        linespacing=1.15)

# 4. one division of the turn
ax = axes[3]
base(ax, "4. One division of the turn")
arc(ax, R_INNER, END_2, VIEW[1])
inner_angles = tuple(t for t in ONE_DIVISION if t >= END_2)
polyline(ax, R_OUT, ONE_DIVISION)
polyline(ax, R_NODE, ONE_DIVISION, lw=1.3, dots=False)
polyline(ax, R_INNER, inner_angles)
shown = [t for t in ONE_DIVISION if VIEW[0] <= t <= VIEW[1]]
for deg in shown:
    lattice_line(ax, deg, color=LINE2 if deg == END_2 else MUTED, lw=1.8 if deg == END_2 else 1.0)
    node(ax, deg)
for rad in (R_OUT, R_NODE, R_INNER):  # the end's line gives the other rim a chord point and the lattice a node
    ax.plot(*pol(rad, END_2), "o", mfc="none", mec=LINE2, mew=1.5, ms=11.5, zorder=10)
# No point of panel 4 stands strictly inside the span of any segment: each is at a segment's end.
points = ([("outer rim point", t) for t in ONE_DIVISION] + [("lattice node", t) for t in ONE_DIVISION]
          + [("inner rim point", t) for t in inner_angles])
for what, t in points:
    for chain in (ONE_DIVISION, inner_angles):
        for t0, t1 in zip(chain[:-1], chain[1:]):
            assert not t0 < t < t1, f"panel 4: {what} at {t} is strictly inside the span {t0}-{t1}"
assert END_2 in ONE_DIVISION
# ... so none is past: a node is nearer the axis than the outer rim's chords, an inner rim point nearer than the
# edges between nodes, at every angle of the division.
for t0, t1 in zip(ONE_DIVISION[:-1], ONE_DIVISION[1:]):
    for t in np.linspace(t0, t1, 7):
        assert np.linalg.norm(on_chord(R_INNER, t0, t1, t)) < np.linalg.norm(on_chord(R_NODE, t0, t1, t))
        assert np.linalg.norm(on_chord(R_NODE, t0, t1, t)) < np.linalg.norm(on_chord(R_OUT, t0, t1, t))
print(f"panel 4: {len(points)} points, none strictly inside a span; the three outlines never cross")
label(ax, "a rim's end\nis a line too", pol(0.80, END_2), (0.30, 0.50), color=LINE2, ha="center")
label(ax, "rims and lattice\nshare every line", pol(0.80, 120), (-0.30, 0.47), color=MUTED, ha="center")

fig.text((W - PANEL_W) / 2 / W, 0.14 / H, "A sketch, not a trace. View along the part's axis.", fontsize=11,
         color=MUTED, va="bottom")
out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name("division.png")
fig.savefig(out, facecolor="white")
print(f"wrote {out}")
