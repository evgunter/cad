---
id: a-confirmed-face-pair-answers-no-curved-run-so-the-sides-it-would-send-are-unpinned
kind: issue
title: No row reaches pass 5′'s confirmed-pair branch on a curved run: the revolved pinwheel's corner arcs stand unrecorded, so the sides that branch sends are unpinned
status: open
opened: 2026-12-04
priority: P3
cost: M
---


Found by PR 8189's reviews (`review/arc-overlap-tie.md` on
`embedcorner/review-arc-overlap-tie`, MINOR-3 and Appendix 2 item 3).
Filed by `embedcorner/arc-overlap-tie`.

**What:** pass 5′ (`census.rs` `pair_curved_edge_edge`) reads a curved
overlap's sides where its record backs it, or where a confirmed face
pair answers for it (`Declared::confine`), as pass 5 does for two lines.
- The record branch is pinned, by
  `census::curved_edge_edge::two_arcs_of_one_circle_overlapping_are_found_unrecorded`
  and `a_cylinder_and_an_annulus_pinched_along_one_circle`.
- The confirmed-pair branch is not: the mutant reading the sides on a
  record alone is green on every row. It is marked unpinned at the site.
- The line lane's twin is pinned:
  `crates/topo/tests/coincident_line_wedges.rs`
  `a_pinwheel_resting_on_confirmed_face_pairs_refuses_its_doubled_core`
  and its `…_beside_an_escalation_…` neighbour both red under pass 5's
  equivalent mutant.

**The curved twin, measured by the reviewer:** the pinwheel of that row,
both profiles revolved (shifted `x + 4`, through 1 rad and 1.25 rad from
0.25).
- Its four corner arcs refuse `CoincidentWedgesOverlap` with their
  records complete.
- Without the edge-edge records they stand `UnrecordedContact`. No
  confirmed pair answers a curved run, because the cross-solid curved
  face pairs read `CensusUndecidable`.

So the branch is unreached, not dead.

**Owed:** a row on which a confirmed face pair answers a curved run and its
wedges overlap. That waits on the census confirming a curved face pair.
The revolved pinwheel is the witness to build it on.

Re-banded P2 to P3 (2026-12-24): what is owed is a pin for a guard, not a change of behaviour.
