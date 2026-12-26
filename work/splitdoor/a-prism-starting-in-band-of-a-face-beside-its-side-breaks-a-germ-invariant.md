---
id: a-prism-starting-in-band-of-a-face-beside-its-side-breaks-a-germ-invariant
kind: issue
title: A prism whose edge starts in band of a brick's face, beside the brick's side, refuses every operation as ClassificationInvariant
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
branch: splitdoor/germ-in-band
pr: 11515
---


Found 2026-12-25 by the review of PR 10816, and traced by its lane.

## The pose

A brick `x ∈ [−run/2, 1]`, `y ∈ [0, 1]`, `z ∈ [−1, 1]`, and a triangular prism, `z ∈ [−0.3, 0.3]`, whose section has its corner 0.5 ε under the brick's face `y = 0`. The prism's edge leaves that corner at a sine of 1e-2 and crosses the plane `run` = 50 ε along, so the brick's side `x = −run/2` stands half way between the two. All four operations refuse:

    ClassificationInvariant { what: "germ record without a clean In/Out transition after rewrite" }

Pinned by `topo`'s `planar_lane_rows::a_prism_starting_in_band_beside_a_side_breaks_a_germ_invariant`. In the review's family (sines 1e-1 to 1e-3, the side at 0.3 to 1.5 of the run, two orientations, both sides of the brick: 240 operations at ε 1e-9) 20 refuse so. PR 10816 does not cause it: the same 20 do with no joined run read at all. On main 5 did, and the other 15 refused earlier, as `CurvedPierceUnsupported`.

## What the trace shows

`recl::mark_germ` is handed a record that still intersects, with one operand's side reading `(On, On)`: both bounds of that sector lie on the partner's plane, so there is no other code to rewrite from. By reading only: the piece of the edge between the corner and the split at the side is 25 ε long, so the tilt over it is within the zero band, and the sector it bounds lies in the face at that arm.

It is not `a-held-germ-can-land-on-a-record-the-lump-cancelled`: requiring `r.intersect` in `find_on_record`, that row's repair, moves none of the 240.

## What would close it

The sector read as lying in the face (the lump's ground), or a typed refusal where an arm is too short to part it, instead of a fault.

## Closed (2026-12-26)

All four operations build, at the volumes that clipping gives (`topo`'s `planar_lane_rows::a_prism_starting_in_band_beside_a_side_builds`, at the three ε).

The trace: the brick's upright edge lies in the prism's long face, and the vertex reading parts that face's corner at its bisector, which runs along the edge. The pair search records no pair for the brick's face, since the two planes are parallel to the tolerance at the corner's shorter edge, 25 ε long. So the event along the edge makes the crossing's record itself (`recl::resolve_edge_sector`), and it took the half that starts at the bisector, whichever half that was. Here that is the half back to the prism's corner, which lies in the brick's face. The crossing now goes on a half that the face parts.

**A different cause from the ridge row's**, `a-ridge-in-band-over-a-notchs-corner-refuses-as-a-kernel-fault`: either mend alone leaves the other row's poses at fault.
