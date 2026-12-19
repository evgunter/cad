---
id: tier3-never-checks-a-planar-loop-is-simple
kind: issue
title: tier 3 never checks a planar loop is simple - a section face whose loop runs through its own vertex passes every tier
status: closed
opened: 2026-10-01
closed: 2026-12-19
priority: P1
cost: M
branch: restfront/planar-loop-simple
pr: 9602
---


Found by the REACH plane × cone split fix pass (PR #3688, 2026-10-01).

## What happens

`topo::validate_geometric` checks a planar face's loop winding sign
(check 6) and its rings' nesting (check 9), but never that the loop is
SIMPLE — that its edges meet only at the vertices they share. A loop
that passes through itself bounds a region of winding 2 somewhere, and
every other tier-3 check reads it as an ordinary face.

## Evidence

Before the split's apex-window fix, the upright cone (`revolve` of the
triangle `(0,0), (1,0), (0,1)` about `y`) cut through `(0, 0.4, 0)` with
normal `(sin 0.5, cos 0.5, 0)` gave a lower half of volume 1.0815, more
than the whole cone (`π/3`), which passed tiers 1, 2 and 3. Its planar
section face carried two edges on one ellipse with parameters
`(π, 7.539)` and `(1.256, π)` — together the whole ellipse — plus a line
chord: the loop ran through its own vertex `(0.732, 0, 0.681)` in the
middle of the first ellipse edge. The split defect is fixed
(`chord_join::run_azimuth_window`); this check would have caught it.

## Acceptance

- Tier 3 refuses, with a typed `ValidationError` naming the face and
  the two edges, a planar face whose loop has two edges meeting
  anywhere but a shared end vertex (edge interior against edge or
  vertex), on line, circle and ellipse carriers; an in-band contact
  escalates.
- A row builds the self-touching section face above (or the same loop
  by hand) and sees the refusal; the shipped corpus stays green.
- Spline and spiric loop edges are named as the check's residue.

Related: the curved-surface half of the same statement is
`validate-tier3-curved-boundary-containment`.

## Closed

Check 9 has a simple-loop arm (`crates/topo/src/loop_simple.rs`, called
by `validate`'s `loop_self_contact_errors` from check 9's face loop on
every planar face): every two distinct edges of one loop whose padded
boxes meet are read through the kernel's curve-pair meeting reader
(`geom_brep::curve_pair::meet`), each span named at its vertices'
points. A meeting at an end of each whose vertices share a point key is
the loop's corner, or a pinch the corner arm reads; any other meeting
refuses `ValidationError::LoopMeetsItself { face, loop, edges }`, and a
reading in band or one the reader cannot finish refuses
`LoopSelfContactUndecided { .., why: SelfContactUnread }` (escalated,
or unread). An edge walked both ways is read once; a shared run from an
end the two edges share is the coincidence tier 3 hands on; one from no
shared end refuses.

Pinned by `tier3_tests::check_9_refuses_a_planar_loop_that_meets_itself`
(a bowtie touching at a vertex inside an edge, two lines crossing, and
the plane × cone section's shape by hand: a loop through its own vertex
in the middle of a circle arc and of an ellipse arc; each with a simple
twin that passes) and `tier3_tests::check_9_escalates_a_loop_contact_in_band`
(the vertex moved a band's width off the line and the ellipse arc).

Rows restated, where tier 3 now refuses a loop within the band of
itself before the clearance door is asked: `narrow_faces_rows` (the dip
to its base), `share_nothing_rows` (the in-band slit ring), the tongue's
far-corner rows, check 9's two corner-crossing rows (their walks cross
themselves away from the pinch, now refused there too) and the
osculating pinch (the arm escalates or passes; the corner arm's words
are unchanged). Disabled red: `holdings_rows::a_face_parted_after_a_substitution_holds_the_tile_only_where_it_lies`,
whose union leaves a cap loop through its own vertex
(`work/cleavetail/a-union-leaves-an-edge-unsplit-under-a-vertex-the-other-operand-touches-it-at.md`).

Residue: a loop's `Spiric`, NURBS and periodic edges
(`work/restfront/check-9-simple-loop-arm-skips-spiric-nurbs-and-periodic-edges.md`),
and faces off the plane (`validate-tier3-curved-boundary-containment`).
