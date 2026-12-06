---
id: a-refusing-departure-ask-spends-minutes-before-it-refuses
kind: issue
title: An embedding ask that refuses at the departure arm on a curved edge spends up to ten minutes first
status: open
opened: 2026-12-06
priority: P0
cost: M
---

## Finding

Measured on `embedgate/gate` (main merged 2026-12-06) by the census in `the-at-rest-gate-certifies-embedding`'s `## Measured (lane C, 2026-12-06)`, harness `embedgate/gate-measure`.

An ask that ends `Refused(Uncertified { arm: Departure, shared: Edge })`
on a curved pair spends up to 640 s before it refuses, at roughly 0.3 s per
split. Of 546 such asks (unweighted), the median is 0.45 s, the total
15,400 s and the worst 639 s (Cylinder/Sphere, 1,969 splits). The worst
asks are all at the Boolean `gate`:

| s | splits | faces' kinds | test |
|---:|---:|---|---|
| 639 | 1,969 | Cylinder/Sphere | `sweep::all` `cylinder_sphere_frame` rows |
| 403 | 1,106 | Cylinder/Cylinder | `a_near_right_angle_drum_pair::a_turn_a_microradian_short_of_square_builds_at_its_sliced_volume` |
| 373 | 2,506 | Sphere/Cylinder | `a_ringed_wall_divided_by_a_carried_chord` |
| 353 | 703 | Cylinder/Sphere | `a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op` |

Refusals are 61% of the gate's seconds over the workspace (49,100 of
80,200 s, `sweep::all` extrapolated), and 48 tests run out a 900 s cap
inside one. The ask stops at its first finding (PR 7319), so the time is
spent before the finding: the departure arm's run measured, then
refined over each cell pair the walk cuts, until the depth floor. A
refusal that costs this much belongs in the walk's own budget. One
candidate: refuse a touching pair once its run enclosure stops
narrowing, instead of at depth 40.
