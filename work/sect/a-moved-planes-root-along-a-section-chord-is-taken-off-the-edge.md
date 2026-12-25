---
id: a-moved-planes-root-along-a-section-chord-is-taken-off-the-edge
kind: issue
title: A plane moved beside a section chord takes its corner's root on another arm of the chord's section, and the offset refuses VertexDisagreement
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 11095, looking for readers that PR 10717 left.

`offset_derive::plane_spline_root` (`crates/topo/src/offset_derive.rs:2482`)
searches a spline carrier's whole knot domain for its meetings with the moved
plane and gives the one nearest the seed. Until PR 10717 a chord on a spline
wall held its net cut to its own ends, so a root off the edge was not there to
find. Now it holds the section's whole curve, and where that curve doubles back
the nearest root can be on the other arm.

**Witness**: `crates/sweep/tests/review_11095_short_chords.rs`,
`probe_an_end_face_moved_along_one_arm_of_a_section` (branch
`sect/review-11095`). A lofted slab with a bump in its `+y` wall, steep on one
side and shallow on the other, is cut by `y ≤ 1.125 + 0.15 x` to one side of the
bump, so its chord is one arm of a U. The end face `x = 0.4` is moved by `d`
with `replace_face_offset`, at the default ε:

| `d` | PR 10717's first parent | `62ec8c7e0` (PR 10717) and `5b63551a2` |
|---|---|---|
| +0.02 | `ReanchorPastCarrierEnd` | moves |
| −0.02 to −0.3 | moves | moves |
| −0.4, −0.5, −0.6, −0.8 | moves, corners on the edge's own arm | `VertexDisagreement`, gap 0.81 to 1.38 m |

The same at both of the two bases tried (`z ≥ −0.5` and `z ≥ −0.45`).
It refuses and was not seen to build a wrong body: the corner's other
candidates disagree with the root.

By reading alone: a window left undecided anywhere on the net refuses the
corner too, though it lies off the edge. A loft's own strut after a split
holds its whole net as well, so this is older than PR 10717 there.
