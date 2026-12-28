---
id: a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget
kind: issue
title: A routed pair neither certified nor shown to cross walks to the pair budget, which a touch or a crossing no deeper than the band pays at 65,536 pairs
status: open
opened: 2026-12-13
priority: P2
cost: H
refs: [a-crossing-between-free-form-faces-that-meet-has-no-side-to-read]
---



## Finding (embed/wedge-clears, 2026-12-14)

Between two faces that share an edge, distance only clears. A pair of
their cells that distance does not clear (`distance_clears` in
`crates/topo/src/clearance.rs`) is routed to the certificate
(`Bound::pair`), and a pair the certificate splits is asked whether it
is shown to cross (`injective::shown_to_cross`). Under the per-cell
depth floor (PR 8930, `Walk::split`) a pair is refused at depth only
where the cell being cut is at the floor, so a routed pair that is
neither certified nor shown to cross halves its other cell until the
pair budget (65,536) refuses it.

Crossings off the shared edge on planes and cylinders are now convicted
early (the tipped base, the seam cylinder, the mitre and the tongue
crossings, in 0.02 to 4 s; they walked to the budget in 350 to 780 s
before the change of side). What still walks to the budget is what the
clause leaves to it (`[topology.tiers]`, "A pair of cells shown to
cross": a touch from one side away from both faces' boundaries, and a
crossing no deeper than the band), and what no reading presents:

| row | verdict | time (gate profile, ε 1e-9) |
|---|---|---|
| sweep `self_intersection_proves_injectivity::a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded` (a valid sliver beside an apex) | `Embedded` at 10⁻⁶ in every pose, since no run gates a certificate (PR 8537) | seconds for all twenty bodies (was 1,817 s) |
| topo `tongue_rows::…::a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded` (a corner within the band) | refused | 424 / 427 s |
| topo `tongue_rows::…::the_control_tongue_is_never_told_it_crosses` (valid, uncertified) | refused | 76 to 78 s |
| sweep `self_intersection_proves_injectivity::a_flat_cone_on_its_base_holds_in_every_pose` (valid; was `…_is_never_told_it_crosses`) | holds in every pose since `embed/flat-cone-routed` (2026-12-20): the root certifies once the rate is read in the carrier's frame, so the routed cells are never made; at 100ε since main's contact reader refuses the 25ε revolve turned at Interval | 0.95 s at 100ε (1.2 s at 25ε; was 80 s) |
| topo `tongue_rows::…::a_dip_no_deeper_than_the_band_is_never_told_it_crosses` (half a band deep) | `Budget{Pairs}` | 59 / 62 s |
| sweep `self_intersection_proves_injectivity::the_carvetail_fold_is_refused_at_its_seam_the_pair_budget_or_a_part_in_the_band_and_never_holds` (NURBS walls, no side) | `Budget{Pairs}` below ε 1e-7 | 7 s |

**Why no stop is kept.** A stop at pair depth 40 refused PR 9056's body
row (`topo a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`),
whose `A ∖ B` is `Embedded` on main, at every depth up to 64; at 80 it
was `Embedded`, but the crossing rows of the time walked to the budget
again. No depth separated the two.

**Open question.** What distinguishes a routed pair the certificate
certifies late (9056's `A ∖ B`) from a touch that never resolves (the
graze, the far corner), so that the walk could stop on that rather than
on depth? Typing such a pair stuck is
`work/embedcone/a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget.md`'s.

## What it costs a PR (BYPIECE, 2026-12-25)

A PR whose diff selects these rows waits on them in its gate. In PR 10999's
slow-set job (29 minutes of tests, 218 rows), four rows took 10 to 19
minutes each and decided its length:
`tongue_rows::*::a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded`
(1,123 s at f64, 984 s at Interval) and
`near_run_bodies::*::a_part_within_the_band_of_the_other_face_refuses_by_name`
(635 s and 628 s). The next longest took 214 s. That is past the
25 minutes that a PR on topo may take.
