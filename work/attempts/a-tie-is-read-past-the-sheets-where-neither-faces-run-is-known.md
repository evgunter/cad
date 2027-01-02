---
id: a-tie-is-read-past-the-sheets-where-neither-faces-run-is-known
kind: issue
title: Where two tied faces leave a vertex and how far neither runs is known, an edge longer than both is still classed as if a wedge stood between them
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P1
cost: M
---

Left by `a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds`
(PR 10991), whose cure reads two tied sheets only as far out as they run.

## What was wrong

`star::run::face_run` gives no run where it does not read a face's boundary, or
where an edge is not met ahead of the vertex. One known run is enough, since the
least of the two sheets' is taken. Where neither was known,
`link::Cone::end_on_sheets` read the side at the probe's distance, and a tie
could be told as a wedge of material. With every run forced unknown, 41 of 416
pairs of the draw below were classed otherwise than over flush solids.

## What is done

- **A side is taken over an unknown run only where it reads zero**, which it then
  does at every lesser length: two corners of one plane need no run. Any other
  side there is refused as `Unsettled::RunUnknown`, and the reference gone past
  leaves its name, so that a box is split by it. A line's cone says so in the
  Boolean's refusal (`LineUnread::RunUnknown`).
- **A face that touches itself at the point has a run.** Its other pass's edges
  start at the vertex or run along the corner's divider, and were met at nothing or
  at a rounding. They are passed over by the Boolean's own record that the vertices
  are one point (`Star::run_past`). One that runs along the divider ends on it, and
  the run then lies between that end and the next exit. Where the face does not hold the divider, or
  the ray is not read, the run is bounded: no less than to the nearest edge that
  does not end at the point, and no more than to the face's farthest point.

With the refusal alone, five rows of
`crates/sweep/tests/a_boolean_where_a_face_touches_itself.rs` lost their results.
They are what found the second.

## The cases, driven (2026-12-29, ε 1e-9)

"Reached" counts readings where neither run is known and the side is not zero,
which the refusal then meets.
The poses are two solids that touch, the second leaning by 0.3 to 0.9 ε, each
classed against the same two flush: 416 pairs in 43 poses built over both, none
classed otherwise, and none refused for a run.

In the fast sets of topo and sweep one row that drives a Boolean reaches it, with
16 references gone past, and builds by another:
`pi_seam_and_kiss_through_the_boolean::a_puck_and_its_rounding_ring_build_as_a_seam`,
whose ring is a torus.

| Case | What was driven | Reached | What guards it |
|---|---|---|---|
| a face that touches itself | nine pairs of solids, six operations each, turned 60 ways | 0; was up to 90 in 9 turns of one operation | has a run: every answer as `main`'s |
| a spiric edge that leaves the vertex | an elbow and a pipe cut flat, 18 pairs | 0 | the Boolean stores the section as a spline, which has a run. **A stored `Curve3::Spiric`, by import, was not tried**: the refusal |
| a spline tangent to the ray, or within a four thousandth of its length of the vertex | a spline barrel's rim, 9 pairs; lofts refuse flush too | 0 | the refusal; no pose found |
| a conic that leaves tangent to the ray | slits along a circle | 0 | refused as `Corner(Straight)`, flush too; else the refusal |
| a pole | a ball in its socket: 331 of 1,116 runs unknown | 0 | every operation refuses flush too, as `VertexReadTwice`; else the refusal |
| a cone's apex | cones tip to tip | 0 | `VertexPairAtConeApex` |
| a torus's or a spline's ray that meets no edge | a notched tube in its socket: 46 of 1,366 runs unknown; notched lofts | 0 | all refuse flush too; else the refusal |
| a conic that comes back on a curved face | walls most of the way round | 0 | has a run on a cylinder, a cone, a sphere, a spheroid (PR 12082); a torus and a spline: the refusal |
| an edge with no cover | null edges | 0 | passed over |

With every run of `face_run` forced unknown, none of the 212 pairs that then
build is classed otherwise.

**Over a box.** The 616 variables of the corpus's 28 documents, each moved alone,
reached none of the wider refusal, of every unknown run whatever its side; they
were not run again with the runs as they now are. Of the same poses driven over boxes, those that certify reach none.
Two solids that lean within the band leave the census open at the middle alone, so
no box about them certifies either way.

These counts are from before the review's fixes, which change a run over a box and
along another pass's edge, and were not taken again.

**What is left** is a tie that refuses, at the cases above; a plain side that does
(`a-plain-side-is-refused-where-one-faces-run-is-not-known`); and
`a-bent-edge-ends-a-face-sooner-than-its-bounded-run-says`.

## The draw of the first cure (2026-12-26, ε 1e-9)

`crates/sweep/tests/long_edges_drawn_over_two_tied_solids.rs`, by `DRAWS=60`: two
solids that touch, one leaning into or off the other by 0.3 to 0.9 ε as far
as they run, cut, united and met with a prism whose edge runs 30 either way
through the touch, in either order, each classed against the same over flush
solids. Seed 1, 60 tools a pose; the lofts on `main` and two of the loft poses
with the cure took 16.

| Pose | On `main` | With the cure | Refuse where flush builds, `main` / cure |
|---|---|---|---|
| blocks end to end: at a corner, a side, a reflex corner | 43 of 400 | 0 of 473 | 135 / 62 |
| walls side by side: planar, drilled | 153 of 426 | 0 of 426 | 50 / 50 |
| a cylinder's wall on a plane, on another, in its socket | 81 of 376 | 0 of 376 | 70 / 70 |
| the same with their tops cut askew | 133 of 375 | 0 of 375 | 116 / 116 |
| a cone's wall in its socket and on its tangent plane, along it and at its ends | 148 of 499 | 0 of 499 | 173 / 173 |
| round bars end to end: half round, a shaft with a flat, half elliptic, a spline barrel | 168 of 725 | 0 of 805 | 146 / 66 |
| discs and stadiums end to end, at the rim | 53 of 209 | 0 of 251 | 91 / 49 |
| a rod cut askew, at the ellipse | 26 of 246 | 0 of 392 | 204 / 58 |
| lofts at a spline edge and on a spline wall | 5 of 35 | 0 of 116 | 0 / 0 |
| slits' tips, foot to foot and over a corner | 29 of 385 | 0 of 385 | 141 / 141 |

Each count is of pairs whose classes differ, of those where both build.

Reflex corners, drilled and curved walls, the ellipse, the splines, the slits and
the round bars were each wrong with some earlier version of the cure, which did
not yet read that boundary. So the list above is what to suspect, though no wrong
class is known at any of it.
