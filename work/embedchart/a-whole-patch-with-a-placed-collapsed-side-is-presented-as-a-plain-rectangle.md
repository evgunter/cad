---
id: a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle
kind: issue
title: A whole spline patch whose collapsed side has no null edge is presented to the departure as a plain rectangle, a possible false certificate no run has read
status: dispatched
branch: embedchart/collapsed-patch-rectangle
opened: 2026-12-07
priority: P1
cost: M
refs: [a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
---

## Finding

Swept by `embedchart/pinned-corner-loft-walls` (PR 8720; §5, the shape
"a face's collapse read from null edges alone"). It is pre-existing:
PR 8720 did not widen it.

`present_chart_in` (`crates/topo/src/injective.rs`) refuses
`Unpresented::Collapsed` on a whole patch (`piece.whole`) only where a
local edge is null (`e.arc.is_none()`). A spline wall whose collapsed
side tier 3 placed at a vertex (`Facts::singular`) holds no null edge
there. Its singular-vertex loop reads the placed vertex, but
`singular_ends` returns `Some([None; 2])` for a NURBS surface, so no side
is clipped there. A whole patch at `V` therefore reaches the departure's
separators, for two-face pairs, as a plain rectangle whose image
collapses a side.

**Never observed.** On the f64 pinned corner through the gate, the walk
ends at the self-pair's refusal (PR 8720's review A,
`review_a_probe_the_walk_ends_at_the_self_pair_refusal` on
`embedchart/pinned-corner-loft-walls-review-a`: 92 cell pairs
abandoned). So the two-face pairs at the side were never read, on main or
on the gate. EMBED's certificate
(`work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`)
is what would let the walk reach them, so this row has to be traced
before that certificate lands. The trace has to settle whether a
rectangle presentation of a patch whose side is one point signs its
separators soundly, or refuses `Collapsed` the way a null edge does
(`Boundary::collapsed` is the one list).
