---
id: the-merge-reads-two-planes-beside-the-face-pair-door-and-acts-on-a-bare-relation
kind: issue
title: The coplanar merge reads two planes through oriented_plane_eq beside the face-pair door and acts on a bare CarrierRelation, so merging two faces takes no whole-face verdict
status: closed
opened: 2026-11-30
priority: P1
cost: M
branch: topo/merge-face-pair-door
pr: 8935
closed: 2026-12-11
---


Found by ONEROUND's unit `a-whole-face-verdict-is-minted-only-from-the-face`, which gave the boolean's "two faces on one carrier" a type with one mint (`topo::boolean::SameCarrier`, minted only inside `boolean::carrier_pair`'s face-pair reading, over a ball enclosing both faces).

`crates/topo/src/merge_faces.rs`, `Body::faces_continue`: an unglued pair of two planes across a shared edge is read by `geom_brep::oriented_plane_eq` directly, over `pair_reach` (the same ball the face-pair door builds, `boolean::carrier_pair::pair_extent`), and `unglued_pair_verdict` takes the result as a bare `Result<CarrierRelation, CarrierEqError>`; any other pair of kinds goes through `boolean::carrier_pair_relation` (`carriers_continue`), also as a bare relation. `SameOriented` merges the two faces.

So the merge is a whole-face actor (it merges two faces onto one) that takes no whole-face verdict in its signature: a `CarrierRelation` written by hand would be accepted by `unglued_pair_verdict`. The extent it reads is right today (both faces' cover balls), so nothing is known wrong.

**Why the unit did not convert it.** The face-pair door reads more than `oriented_plane_eq` does: after the plane ladder decides one plane, `geom_brep::carrier_eq::pair_door_reading` decides the pair's displacement bound Zero over the extent (`coincident_over_extent`) and refuses `Undecided` where it is not. Routing the planar merge through the one mint adds that reading to every merge the kernel runs (each boolean and split ends in one): a verdict that can move from "merge" to an in-band refusal, to be measured per decision and, if a class of valid bodies newly refuses, taken to Ev before it lands (PR 7140). That is a unit of its own.

**Wanted.** `faces_continue` reads every unglued pair through the face-pair door and the merge's grouping takes `SameCarrier` (aligned); `unglued_pair_verdict` goes. The one-key rung (two faces already on one record, same sense) stays as it is: an earlier act left them there on a verdict of its own.

The one-record act this file's `#[cfg(test)]` door mints (`merge_coplanar_faces_glued`) states its coincidence through `one_record::DecidedBy::stated`, a test-only witness.

**Measured (branch `topo/merge-face-pair-door`).** Through the door as it
read two planes over the ball, the split fuzz row
`split_through_an_apex::random_bases_with_corners_in_the_band_split_sound`
refused six splits of random base 2 at every eps row: two faces within
`0.9 ε` of each other at every point whose bound over their ball read
`1.06 ε`. The door now reads two planes' gap over the faces' boundaries
by the class reading's own reader
(`work/honeone/the-face-pair-doors-plane-displacement-is-read-over-the-ball-not-the-faces.md`,
PR 8935), and the row is green at all three.

## Closed 2026-12-11

PR 8935 merged at 2ff36e5fe9 (single Opus FULL review, fix pass done). The merge groups unglued planar pairs only through the face-pair door (`Continuation<T>`), and the door reads two planes over the faces' boundaries through `FacesReach` and one `PlaneGap`, shared with `worst_cell`. The apex split pairs now build; nothing moved One→Undecided. Follow-up: `work/charttail/chart-region-reads-two-planes-over-two-faces-beside-the-face-pair-doors-reader.md` (P3).
