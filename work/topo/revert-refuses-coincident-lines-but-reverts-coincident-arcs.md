---
id: revert-refuses-coincident-lines-but-reverts-coincident-arcs
kind: issue
title: Body::revert refuses two coincident line edges but reverts two coincident arcs, so subtract builds a cavity whose arcs' wedges overlap
status: open
opened: 2026-12-04
priority: P2
---


Found by the FULL review of PR 8189 (`embedcorner/arc-overlap-tie`,
`review/arc-overlap-tie.md` on `embedcorner/review-arc-overlap-tie`,
NOTE-3), filed by that lane.

**What:** `Body::revert` (`crates/topo/src/revert.rs`) refuses a body
with two distinct edges on one line (`RevertError::CoincidentEdges`,
read through `census::collinear_overlaps`). It has no such reading for
two edges on one curve. The curved keel's slit half
(`crates/sweep/tests/a_curved_keel_in_the_plane.rs` `keeled`, split at
`y = 1`) reverts at all 12 halves the review built, and
`subtract(brick, slit half)` builds the cavity body. Each keel arc then
bounds the turn less its own wedge, so the two arcs' wedges overlap.
The line keel's twin refuses at the revert.

**Since PR 8189:** tier 3′ reads the two arcs' wedges
(`census::curved_overlap_sides`), so that body refuses
`CoincidentWedgesOverlap` at tier 3′ with its records complete
(`a_curved_keel_in_the_plane::a_curved_keels_lips_are_read_by_their_sides_right_side_and_wrong`).
The `∖` door still builds it and ships it, refusing only where a gate
reads tier 3′. The line case refuses at the door.

**Owed:** the coincident-edge refusal over curves too, with a curve
reading of its own of where two edges lie on one curve (the census's
`curved::one_curve_overlap` reads it pairwise). Or the re-pairing
`revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet`
builds, which retires both. That row's "Coincident curved edges are
outside both readers" is this row's ground.
