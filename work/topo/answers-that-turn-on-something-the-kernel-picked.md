---
id: answers-that-turn-on-something-the-kernel-picked
kind: issue
title: Answers that turn on something the kernel picked: the list, by cause
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [11426]
---


The list for `[intrinsic.picked]`. It is from one search (2026-12-26, at `122462aba6b`), through what the kernel picks and what hands an answer out. **It is not proved complete.** The join, section and merge code was covered by rows and READMEs, not line by line, and so were the arguments of fillets, shells, offsets, patterns, lofts and sweeps. Mates, patterns along an edge, clearance witnesses, STEP round trips and meshes were not run.

"Ordinary" is E, everyday; U, unusual; N, only within a few ε of flush.

## A. A direction that nobody wrote

| What | Ordinary | Row |
|---|---|---|
| the angle between two faces: a washer's flat faces read 0 degrees revolved, 180 extruded | E | `work/coincide/a-face-read-as-a-plane-has-no-stated-sense.md` |
| the angle between two edges or axes | E | `work/refs/the-angle-between-two-edges-or-axes-turns-on-which-way-each-is-stored.md` |
| axis, direction and pivot poses | E | `work/refs/an-axis-or-direction-read-off-an-edge-or-a-round-wall-has-a-sense-nobody-wrote.md` |
| an axis mate in the viewer | E | `work/ux/an-axis-mate-between-two-rims-opens-by-their-axes.md` |

**Cure:** a face's sense is its outward normal. An edge or an axis has one only where the author states it.

## B. A stored origin or reference direction

| What | Ordinary | Row |
|---|---|---|
| selecting by distance from a plane | E | `work/refs/plane-distance-reads-a-face-at-its-carrier-origin-a-contingent-point.md` |
| `face_frame` and `edge_frame` | E | `work/refs/face-frame-and-edge-frame-hand-out-an-origin-and-directions-that-the-kernel-picked.md` |
| a partial revolve's joint centre | U | `work/lathe/a-partial-revolves-joint-centre-is-contingent-on-the-loops-cuts.md` |
| a near-circular ellipse's reference direction | N | `work/germ/edge-pose-reads-a-near-circular-ellipses-u-ref-off-its-semi-axes.md` |

**Cure:** ask the face or the edge (its least and greatest distance), or the plane or axis as a whole.

## C. The vertex on a closed curve, and seams

| What | Ordinary | Row |
|---|---|---|
| a hole's rim vertex in selections, distances and poses | E | `work/refs/a-hole-rims-vertex-answers-selections-distances-and-poses-though-its-place-is-a-convention.md` |
| a seam's place changes the faces that result | U | `work/borders/a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order.md`, `work/honejoin/a-curved-coincident-wall-ships-its-seam-where-operand-a-ends.md` |

**Cure:** leave a conventional vertex out of answers.

## D. Which member, tool or loop comes first

| Row | Ordinary |
|---|---|
| `work/topo/a-unions-stacked-coaxial-walls-finish-as-one-face-or-two-by-member-order.md` | E |
| `work/borders/an-edge-a-cut-joins-from-two-of-its-tools-parts-is-named-for-one-of-them.md` | E |
| `work/borders/a-groove-along-a-slots-wall-leaves-two-more-vertices-when-the-slot-is-cut-first.md` | E |
| `work/borders/a-union-of-two-cone-collars-and-a-post-depends-on-member-order.md` | U |
| `work/partorder/which-operand-names-a-vertex-vertex-pinch-vertex-follows-the-cone-split.md` | U |
| `work/borders/off-a-plane-lost-regions-are-linked-by-the-cells-they-share.md` | U |
| `work/partorder/a-flush-pairs-rim-point-is-spelled-two-ways-by-fold-order.md` | U |
| `work/partorder/a-unions-member-edge-group-size-reads-the-fold-steps-spelling.md` | U |
| `work/borders/section-face-and-hole-rim-are-ordinals-over-their-group.md` | U |
| `work/refs/a-split-calls-a-whole-face-a-piece-in-one-facing.md` | U |
| `work/sectarms/a-round-spline-island-merges-or-is-skipped-by-listing-order.md` | U |
| `work/nearcopy/an-answer-about-two-rims-rests-on-which-face-comes-first.md` | U |
| `work/lathe/a-revolved-cylinders-sensitivity-reads-one-end-of-its-leg.md` | U |
| `work/topo/a-sensitivity-through-a-merged-face-may-follow-the-first-member.md` | U, inferred |
| `work/splice/a-shallow-edge-that-ends-on-a-faces-corner-keeps-a-record-by-member-order.md` | N |
| `work/partorder/near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders.md` | N |
| `work/profile/the-fillet-pick-ranks-candidates-on-the-joints-place-along-its-leg.md` | N |

**Cure:** finish on the whole body, choose the kept record by a rule that is symmetric in the members, and name a merged thing by the set that it came from.

## E. Where an edge goes when two faces barely part

| What | Row |
|---|---|
| a split at a corner within ε of its plane | `work/topo/a-split-puts-its-edge-at-a-corner-within-epsilon-however-far-the-exact-edge-is.md` |
| rounding | `work/topo/rounding-places-a-crossing-of-two-near-parallel-planes-by-more-than-epsilon.md` |

All N. **Cure:** no exact place can be shown, so the answer has to say how far off it may be.

**Not on the list: whose surface a glued face keeps.** The first listed member's, so the order can move an edge by many ε where a third face meets the glued one at a shallow angle: one corner at x = 0.5 in 21 of 24 orders and 28.6 ε away in the other 3 (the review of PR 10872, at ε 1e-6). The list is the author's, and Ev ruled that this stands and is said (PRs 4323 and 8547).

## Refusals

More than 20 rows where an order, a seam or a pose decides only whether the kernel refuses. A refusal is no wrong answer, and `[operations.operators]` already calls one that turns on order a kernel defect. They are in their own programs.

## Clean

Distances and gaps between faces, planes as poses, face lean, edge turn, a sketch on a face, flags, profiles traced from a face, vertex names at crossings, volume and area.

**Closes when** each row above is closed, or Ev has ruled that its answer may stand.
