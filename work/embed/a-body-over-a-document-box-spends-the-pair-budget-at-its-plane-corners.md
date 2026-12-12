---
id: a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners
kind: issue
title: A body built over a document box at Sym<Interval> spends the pair budget at its plane corners: present_plane's frame coordinates are uncertified at an enclosure vertex, or both sides present and no separator certifies
status: open
opened: 2026-12-10
priority: P1
---


## Finding

From EMBEDWALK's second residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`
(2026-12-11), harness `embedwalk/umbrella-trace-2-probe` (MEASUREMENT
ONLY: the gate's ask logged and passed on main `7a8a776386`, each
refused pair traced, each departure split's presentation states named
with the `injective.rs` line of its `Unpresented::Local`). Hosted
`probe.yml` runs 48704418242 and 48707744177 (`editor-core`, slow set,
default ε).

Two `editor-core` tests build bodies at `Sym<Interval>` over a
document box, and their vertices are enclosures up to 0.09 m wide:
- `a_taken_slab_over_a_box_is_never_refused_as_a_flip::a_slab_under_a_taker_over_wider_boxes_is_never_refused_as_a_flip`:
  1 of 24 asks refuses `Budget(Pairs)`, on Plane `5v1` / Plane `6v1`,
  which share an edge (receipt 65,518 splits, 29,986 discharged, 430
  certified).
- `witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`:
  8 of 20 asks refuse `Budget(Pairs)` and 2 refuse
  `Uncertified { Departure }` at an edge, all on Plane `1v1` /
  Plane `4v1` (for example 65,507 splits, 2,091 discharged).

**Where the splits go.** Nearly all are departure splits at plane
corners:
- On the slab, the four plane pairs at the shared corner (`4v1`/`5v1`,
  `3v1`/`4v1`, `3v1`/`6v1`, `5v1`/`6v1`) spend 12,882 to 14,919 splits
  each with a side `Local` at `present_plane`'s frame-coordinate check
  (the cell's coordinates `x` and `y` in the corner's frame are not
  certified: `present_plane`'s `is_certified` check on them).
- On the round hole, the plane pairs `1v1`/`3v3`, `2v1`/`3v3`,
  `1v1`/`4v1` and `2v1`/`4v1` spend 42,002, 23,447, 20,987 and 20,048
  splits with the first side presented as two pieces (`P2`, a side and
  a point). At the refused pair the other side is `Local` at the same
  frame-coordinate check.

**The cell pairs at the budget.** On the slab, at depth 31, the cells
are about 0.1 m across. The planes meet at 90°, and their carriers
sampled over the cells come within `1.9e-2`. The best of the five
support directions reads `0`. On the round hole, at depth 25, the cells
are 0.29 m and 0.21 m, and the samples come within `1.8e-2` at 90°.

## Reading

A corner whose vertex is an enclosure several centimetres wide gives
`present_plane` a frame whose coordinates for a smaller cell are no
better certified than for a larger one. Halving does not narrow the
vertex, so the arm stays `Local` at every depth and the pair spends the
budget.

## Not determined

- Whether these bodies are embedded over the whole box: the gate asks
  one question of the box's enclosures, and a vertex 0.09 m wide may
  admit members that cross.
- Whether the same shape refuses at `f64` for any member: these are
  asked only at `Sym<Interval>`.
