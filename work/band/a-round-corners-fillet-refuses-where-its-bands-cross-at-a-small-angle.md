---
id: a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle
kind: issue
title: "blend: at a corner with a round rim a fillet refuses where its two bands cross at a small angle: a rim near tangent there, a size close under the largest, or scattered sizes at any angle, more of them at a coarse tolerance"
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Two rolled bands at a corner with a round rim touch where their trims
cross on the face they share, and part from there as fast as the trims'
angle. Where they part too slowly for the tolerance the fillet refuses
`UnbuiltEnd::SeamUnread`, and the chamfer, whose bands cross at an angle all
along, builds: it built everywhere below, and the refusal offers it. A user
meets it three ways. Measured 2026-12-25 on an L-shaped plate's run of a
line, an arc of radius about 0.4 and a line, at eight sizes from 0.003 to
0.15.

**A coarse ε.** At 1e-6 an everyday corner can refuse, in no order: 8 of
the 88 below that stand 0.3 rad (17°) or more off tangent. A negative angle
is an arc that sweeps short of its quarter turn.

| off tangent, rad | 0.15 | 0.1 | 0.05 | 0.03 | 0.02 | 0.01 | 0.005 | 0.003 |
|---|---|---|---|---|---|---|---|---|
| −1.0 | builds | builds | builds | builds | refuses | builds | builds | builds |
| −0.8 | builds | builds | builds | builds | builds | builds | builds | builds |
| −0.6 | builds | builds | builds | builds | builds | builds | refuses | refuses |
| −0.5 | builds | builds | builds | builds | builds | builds | builds | builds |
| −0.4 | builds | builds | builds | builds | builds | builds | builds | builds |
| −0.3 | builds | builds | builds | builds | refuses | builds | builds | refuses |
| −0.2 | builds | builds | builds | builds | builds | refuses | builds | refuses |
| −0.1 | refuses | builds | refuses | refuses | refuses | refuses | builds | refuses |
| 0.05 | refuses | refuses | refuses | refuses | refuses | refuses | refuses | refuses |
| 0.1 | builds | builds | refuses | refuses | refuses | refuses | builds | refuses |
| 0.2 | builds | builds | builds | builds | builds | refuses | builds | refuses |
| 0.3 | builds | builds | builds | builds | builds | builds | builds | refuses |
| 0.4 | builds | builds | builds | refuses | builds | builds | builds | builds |
| 0.5 | builds | builds | builds | builds | builds | builds | builds | builds |
| 0.6 | builds | builds | builds | builds | builds | builds | builds | refuses |
| 0.8 | builds | builds | builds | builds | builds | builds | builds | builds |

Over the same 128, 5 refuse at ε 1e-7, and none at 1e-9 or 2e-12. A corner
square to its arc, the half disc's, built at every size tried from 0.001 to
0.45, at 1e-6, 1e-7 and 1e-9.

**A corner that is nearly tangent.** An arc drawn, or imported, a degree or
two off tangent to its line refuses the fillet:

| ε | built at each of the eight sizes from | refused at each of them up to |
|---|---|---|
| 1e-9 | 0.035 rad (2°) off tangent | 0.02 rad (1.1°) |
| 2e-12 | 0.04 rad (2.3°) | 0.025 rad (1.4°) |

Within ε of touching, neither verb reads a crossing, and both refuse
`NearlyTangent`.

The eight sizes are a sample, and between them others refuse. PR 11084's
review found, at 1e-9, refusals 3° off tangent at 0.02 and 0.04, 5° off at
0.0005, 12° off at 0.01, 20° off in one pose at 0.006, and a 60° segment at
0.9999 of its largest, which the last table has as built in another pose.

**A size just under the largest.** The size where the bands come apart is
known in closed form (½ on the half disc of radius 1). Whole top rim:

| ε | builds up to | refuses from |
|---|---|---|
| 1e-6 | 0.5 − 2e-4 | 0.5 − 1e-4 |
| 1e-9 | 0.5 − 5e-6 | 0.5 − 3e-6 |
| 2e-12 | 0.5 − 2e-4 | 0.5 − 1e-4 |

**A thin segment**, whose two corners stand close together, whole top rim,
radius 1, at shares of the largest size, the edges asked for in either order
alike:

| the arc's turn (height) | 1e-9 | 1e-6 |
|---|---|---|
| 180° (1), 120° (0.5) | builds to 0.9999 | builds to 0.999 |
| 60° (0.134) | builds to 0.9999 | builds to 0.997, but for one size |
| 30° (0.034) | builds to 0.9999 | builds from 0.1 to 0.97 |
| 15° (0.0086) | builds to 0.999 (read in one order) | refuses at every size |

**Where it stops.** The seam's fit is not what refuses: its points are
spaced by the branch point of the rims' crossing (`Seam::crowd`), and it
is within its bound. Limb 3 of the certificate refuses, its transversality
straddling zero in a box beside the node
(`crates/geom-brep/src/ssi/certify.rs`), or, at the coarse ε, its margin
landing in the band ((1e-6, 1e-5), read as 1.3e-6 to 5.7e-6). Where the
trims cross at a sine `s`, the bands' angle at a distance `d` from the node
is about `s·d` over the ball's radius, while a box's own spread is about its
width. A box's pad is a fixed share of `d` (`NODE_PAD_SHARE`,
`NODE_PAD_SHARE_R3`), so for a small enough `s` the spread wins at every
scale.

Which corners refuse at a coarse ε turns on where the boxes fall beside the
node, so on the knots that the fit is given toward it (`SEAM_GRADE`). Of 96
corners 0.2 rad or more off tangent, at 1e-6, a knot at 0.85 of the last
leaves 11 refused, 0.75 leaves 24, 0.5 leaves 30 and 0.9 leaves 20. No share
cures it, and none moves the largest size's strip. Over the review's 104
fillets, at 1e-6 and at 1e-9, 0.75 refuses 19 and 5, 0.85 refuses 24 and 5,
and 0.9 refuses 18 and 8, so which is best turns on the sample.

**What gets a person through.** Of 19 fillets that refuse at 1e-6, the
chamfer builds all, a tolerance of 1e-9 builds all, and half the size builds
5. So the refusal offers the first two, and no smaller size.

**A way round it, where the upright may be rounded too**: with all three
edges of the corner asked for, the bands meet a patch and not each other, no
seam is read, and the fillet builds from 1e-3 rad off tangent at ε 1e-9
(`band_round_patch::a_nearly_tangent_corner_takes_a_patch`). The refusal does
not offer it: at a corner whose upright rounds the other way it refuses.

**The cure is in the certificate.** Beside a node it would have to take a
box's pad from the angle that the node's own reading finds between its two
arcs, where it takes a fixed share of the distance today; or read a torus's
gradient against the partner's about one point, which drops the spread's
first order. At a coarse ε the margin that lands in the band is a length, the
sine times the box's own reach, so the first box past the node's cube has to
stand far enough out for it: the cube's width would have to follow the angle
as well. Nothing in the carve can do either.
