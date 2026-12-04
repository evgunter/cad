---
id: revert-refuses-coincident-lines-but-reverts-coincident-arcs
kind: issue
title: Body::revert refuses two coincident line edges but reverts two coincident arcs, so subtract builds a cavity whose arcs' wedges overlap
status: closed
closed: 2026-12-04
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

## Closed (2026-12-04, EMBEDCORNER `embedcorner/arc-overlap-tie`, PR 8189)

By ruling (orchestrator, after the delta review's MAJOR-2): the line
twin's rule on curves, in this PR.

- **∖ refuses before it reverts.** `boolean::ops::no_unjoined_coincidence` is
  ∖'s check on an operand part it reverts with nothing joining
  afterwards: the containment fallback's cavity and the single-operand
  fallback's B. It now reads curved pairs too
  (`census::curved_overlaps`, pairwise through `census::curved_overlap`
  and `curved::one_curve_overlap`), and refuses one as
  `RevertError::CoincidentArcs`. `subtract(brick, keel slit half)`
  refuses so at all 18 slit poses
  (`a_curved_keel_in_the_plane::a_curved_keels_lips_are_read_by_their_sides_right_side_and_wrong`).
- **Every finishing door refuses the wrong side at tier 3.** `Body::revert`
  and the void door read coincident lines by structure alone, and hold
  no band to read a curve by. They still revert two coincident arcs.
  What they leave cannot finish: tier 3 passes two curved sides that
  curve alike at a vertex only where the census reads their two wedges
  disjoint (`census::curved_tie`). It refuses the reversed slit's lips
  with the census's own `CoincidentWedgesOverlap`, as main refused them
  `HigherOrder`. The same holds for ∖'s joined path, which reverts its
  kept B part (`boolean::finish`), and for ∪ and ∩.
- **Left:** an overlap of two curved edges that do not tie at a vertex
  (one's ends on the other's interior), reverted by `Body::revert` or
  the void door, is read only where tier 3′ runs (pass 5′'s side
  reading). Main read it nowhere. Open as
  `work/embedcorner/a-reversed-curved-pinch-through-insert-voids-passes-tier-3-untied.md`. The re-pairing
  `revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet`
  would retire it with the line case's.
