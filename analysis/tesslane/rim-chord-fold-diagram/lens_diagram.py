"""The rim-chord fold and its two cures, for [ev] PR 8761.

Seen along the axis of a turned part: a shallow step whose large rim has
radius 1 and whose small rim has radius 0.95, the rims drawn at five
pieces a turn (a 72 degree chord), where the lens is deepest.
"""
import sys

import matplotlib
import numpy as np

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Polygon

INK = "#1b1f24"
FACE = "#dbe7f5"
LENS = "#f4c05a"
LENS_OK = "#faeac4"
BAD = "#b83227"
GOOD = "#1c7a4c"
MUTED = "#5f6875"

R, r = 1.0, 0.95
half = np.radians(36.0)
A = R * np.array([-np.sin(half), np.cos(half)])
B = R * np.array([np.sin(half), np.cos(half)])
V = np.array([0.0, r])  # a vertex of the small rim's polygon
XL, YL = (-0.78, 0.78), (0.60, 1.05)


def circle(rad, a0=140.0, a1=40.0, n=300):
    t = np.radians(np.linspace(a0, a1, n))
    return np.c_[rad * np.cos(t), rad * np.sin(t)]


def lens(ax, p, q, color):
    a0, a1 = np.degrees(np.arctan2(p[1], p[0])), np.degrees(np.arctan2(q[1], q[0]))
    ax.add_patch(Polygon(circle(R, a0, a1, 90), closed=True, fc=color, ec="none", zorder=1))


def chord(ax, p, q):
    ax.plot([p[0], q[0]], [p[1], q[1]], color=INK, lw=2.4, zorder=4, solid_capstyle="round")
    for e in (p, q):
        ax.plot(*e, "o", color=INK, ms=6, zorder=5)


def base(ax, title, inner=True):
    ax.set_aspect("equal")
    ax.set_xlim(*XL)
    ax.set_ylim(*YL)
    ax.axis("off")
    ax.set_title(title, fontsize=14, color=INK, loc="left", pad=6, fontweight="bold")
    big = circle(R)
    if inner:
        small = circle(r)
        ax.add_patch(Polygon(np.r_[big, small[::-1]], closed=True, fc=FACE, ec="none", zorder=0))
        ax.plot(small[:, 0], small[:, 1], color=INK, lw=1.2, zorder=3)
    else:
        ax.add_patch(Polygon(np.r_[big, [[0.9, 0.5], [-0.9, 0.5]]], closed=True, fc=FACE, ec="none", zorder=0))
    ax.plot(big[:, 0], big[:, 1], color=INK, lw=1.6, zorder=3)


fig = plt.figure(figsize=(8.2, 13.6), dpi=150)
fig.patch.set_facecolor("white")
gs = fig.add_gridspec(6, 1, height_ratios=[2.5, 1.25, 2.5, 1.05, 2.5, 1.25], left=0.04, right=0.985,
                      top=0.97, bottom=0.095, hspace=0.12)
axes = [fig.add_subplot(gs[i]) for i in (0, 2, 4)]
captions = {axes[i]: fig.add_subplot(gs[2 * i + 1]) for i in range(3)}
for c_ax in captions.values():
    c_ax.axis("off")


def caption(ax, text):
    captions[ax].text(0.0, 0.92, text, transform=captions[ax].transAxes, fontsize=11.5, color=INK, va="top",
                      linespacing=1.35)

# 1. the defect
ax = axes[0]
base(ax, "The defect: a boundary point in a chord's lens")
lens(ax, A, B, LENS)
chord(ax, A, B)
ax.add_patch(Polygon([A, B, V], closed=True, fc=BAD, alpha=0.28, ec=BAD, lw=1.5, zorder=2))
ax.plot(*V, "o", color=BAD, ms=7.5, zorder=7)
ax.text(0.0, 0.775, "chord of the large rim", fontsize=10.5, color=INK, ha="center")
ax.text(-0.33, 0.985, "lens", fontsize=11, color="#8a5a00", ha="center", fontweight="bold")
ax.annotate("large rim", xy=(0.62, 0.785), xytext=(0.40, 0.66), fontsize=10, color=INK,
            arrowprops=dict(arrowstyle="-", color=INK, lw=0.7))
ax.annotate("small rim", xy=(0.585, 0.748), xytext=(0.18, 0.66), fontsize=10, color=INK,
            arrowprops=dict(arrowstyle="-", color=INK, lw=0.7))
ax.annotate("a point of the small rim", xy=V, xytext=(0.20, 1.015), fontsize=10.5, color=BAD,
            arrowprops=dict(arrowstyle="-", color=BAD, lw=0.9))
caption(ax,
        "The mesh draws the large rim as straight chords. The lens (amber) is inside the\n"
        "face but outside the chorded outline. The small rim should lie inside the large\n"
        "one; here a point of it lies past the chord, so its triangle with the chord (red)\n"
        "is wound into the face: a fold, and the face refuses. With a small hole in the\n"
        "lens in place of the rim, the hole is silently filled.")

# 2. rule 2
ax = axes[1]
base(ax, "Rule 2: that chord gets one more point")
M = R * V / np.linalg.norm(V)
lens(ax, A, M, LENS_OK)
lens(ax, M, B, LENS_OK)
ax.plot([A[0], B[0]], [A[1], B[1]], color=MUTED, lw=1.2, ls=(0, (4, 3)), zorder=2)
ax.add_patch(Polygon([A, M, V], closed=True, fc=GOOD, alpha=0.16, ec=GOOD, lw=1.2, zorder=2))
ax.add_patch(Polygon([M, B, V], closed=True, fc=GOOD, alpha=0.16, ec=GOOD, lw=1.2, zorder=2))
chord(ax, A, M)
chord(ax, M, B)
ax.plot(*V, "o", color=INK, ms=6.5, zorder=7)
ax.plot(*M, "o", color=GOOD, ms=9, zorder=8)
ax.annotate("new rim point: the arc's point\nnearest the offender", xy=M, xytext=(0.20, 1.005), fontsize=10.5,
            color=GOOD, va="center", arrowprops=dict(arrowstyle="-", color=GOOD, lw=0.9))
caption(ax,
        "The chord is cut at the point of its arc nearest the offending point. The small\n"
        "rim's point is now inside the outline and its triangles (green) are wound right.\n"
        "The cut is made where every edge's points are picked, before any face is meshed,\n"
        "so both faces on the rim share it. Plane, cylinder and cone faces.")

# 3. rule 1
ax = axes[2]
base(ax, "Rule 1: a folded grid node is taken out", inner=False)
lens(ax, A, B, LENS)
chord(ax, A, B)
for rad in (0.90, 0.76, 0.62):
    for deg in (60, 75, 90, 105, 120):
        g = rad * np.array([np.cos(np.radians(deg)), np.sin(np.radians(deg))])
        ax.plot(*g, "o", color=MUTED, ms=4.5, zorder=3)
N = np.array([0.0, 0.90])
ax.add_patch(Polygon([A, B, N], closed=True, fc=BAD, alpha=0.28, ec=BAD, lw=1.5, zorder=2))
ax.plot(*N, "o", color=BAD, ms=8, zorder=7)
ax.plot(*N, "x", color=INK, ms=15, mew=2.4, zorder=8)
c = N.copy()
for _ in range(3):
    c = (A + B + c) / 3.0
    ax.plot(*c, "o", mfc="white", mec=BAD, mew=1.3, ms=5.5, zorder=7)
ax.annotate("a node of the face's own grid,\npast the chord", xy=N, xytext=(0.22, 1.0), fontsize=10.5, color=BAD,
            va="center", arrowprops=dict(arrowstyle="-", color=BAD, lw=0.9))
ax.annotate("today's cure: add the\ntriangle's centre", xy=(A + B + N) / 3.0 + np.array([0.012, -0.004]),
            xytext=(0.47, 0.70), fontsize=10.5, color=BAD, va="center",
            arrowprops=dict(arrowstyle="-", color=BAD, lw=0.9))
caption(ax,
        "The same fold, made by one of the mesher's own grid nodes (grey) and two rim\n"
        "points. Today's cure adds the folded triangle's centre (open dots), which is in\n"
        "the same lens, so it folds again and walks onto the rim: 18 and 31 rounds\n"
        "measured, then a refusal. Rule 1 takes the node out for good and triangulates\n"
        "again; no point is added. Every kind of face.")

fig.text(0.04, 0.012,
         "Seen along the axis of a turned part: large rim of radius 1, small rim 0.95, drawn at five pieces a turn\n"
         "(a 72° chord passes 0.81 of the radius from the axis; at today's eight it passes 0.92, so the measured\n"
         "frustum's small rim, at 0.95, is still past it). On a cylinder or cone the test is read in space.\n"
         "A torus or sphere face gets rule 1 only.",
         fontsize=9.8, color=MUTED, va="bottom", linespacing=1.35)
fig.savefig(sys.argv[1], facecolor="white")
