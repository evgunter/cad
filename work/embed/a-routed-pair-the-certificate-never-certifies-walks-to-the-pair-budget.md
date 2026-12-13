---
id: a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget
kind: issue
title: A routed pair the certificate never certifies walks to the pair budget: a crossing between faces that share an edge is refused only at 65,536 pairs
status: open
opened: 2026-12-13
priority: P2
cost: H
---



## Finding (embed/wedge-clears, 2026-12-13)

Between two faces that share an edge, distance only clears. A pair of
their cells that distance does not clear (after every distance-path
clear: `distance_clears` in `crates/topo/src/clearance.rs`) is routed to
the certificate (`Bound::pair`). Under the per-cell depth floor (PR
8930, `Walk::split`), a pair is refused at depth only when the cell
being cut is at the floor. So a routed pair the certificate never
certifies, a real crossing, halves its other cell until the pair budget
(65,536) refuses it. The crossing is refused rather than convicted, but
only at the budget.

**Times** (gate profile: dev, opt-level 1; each row alone, `-j 1`). The
first column is a stop at pair depth 40 for routed pairs (tried and
dropped). The others are the per-cell floor, which is the code:

| row (`sweep self_intersection_proves_injectivity::`) | stop at pair depth 40 | floor, ε 1e-9 | floor, 1e-6 | floor, 1e-12 |
|---|---|---|---|---|
| `a_base_tipped_through_a_cut_cones_wall_never_reads_embedded` | 43.3 s, `Uncertified{Departure}` | 644 s, `Budget{Pairs}` | 1,022 s | 631 s |
| `a_seam_crossing_cylinder_pierced_by_a_face_on_its_edge_never_holds` | 12.0 s | 347 s | 352 s | 340 s |
| `the_carvetail_fold_is_refused_at_its_seam_and_never_holds` | 7.3 s | 9.2 s | 4.0 s (`SecondOrder` at the seam, not the budget) | 9.2 s |
| `a_cone_cut_a_millionth_past_a_graze_runs_out_of_pairs_and_a_hundred_thousandth_is_embedded` (main's row) | 559 s, `Uncertified{Departure}` | 2,407 s, `Budget{Pairs}` as on main (main: 2,568 s) | | |

**Why no stop is kept.** A stop at pair depth 40 refused PR 9056's body
row (`topo a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`).
Its `A ∖ B` is `Embedded` on main and was refused
`Uncertified { Departure }` at faces that share an edge. With the stop
at 41, 44, 48, 56 or 64 it was still refused. At 80 it was `Embedded`,
but at 80 all four rows above walked to the budget again (tipped base
302 s, seam cylinder 378 s, carvetail 9.9 s, graze every 10⁻⁶ pose
`Budget{Pairs}`). No depth separated the two.

**Open question.** What distinguishes a routed pair the certificate
certifies late (9056's `A ∖ B`, on a block's corner with a thin tool
face) from one it never certifies (the tipped base, the seam cylinder,
the carvetail fold, the graze cone), so that a stop could key on that
rather than on depth? Candidates to measure: the arm and shared cell of
the pair's last `Split`, whether its pieces' presentations change across
halvings, and whether the separator's margin over the pair is shrinking
or stuck at a crossing.
