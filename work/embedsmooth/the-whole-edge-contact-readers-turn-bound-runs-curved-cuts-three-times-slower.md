---
id: the-whole-edge-contact-readers-turn-bound-runs-curved-cuts-three-times-slower
kind: issue
title: Since the whole-edge contact reader (PR 9514) a boolean's curved cuts cost about three times what they did, and the nightly's 1e-12 legs end at their budget with a third of their tests unread
status: closed
opened: 2026-12-22
priority: P1
cost: M
closed: 2026-12-24
pr: 9707
---

Found by GREEN lane D on 2026-12-22, sorting nightlies 50585610945, 50735113468 and 50980679397 (`work/green/main-red-twelve-nightly-rows-no-row-holds-at-3787c9bca9.md`).

## Measured

`sweep::all germ_torus_components::a_ball_round_the_donuts_axis_passes_the_germ_mint` at the default ε, `sweep`'s `all` built at opt-level 1 with the test crate at 0 (the nightly's build), CPU seconds alone on one machine:

| main at | | CPU |
|---|---|---|
| `48ce8e0285` | the first parent of PR 9514's merge | 41.8 s |
| `cee484d9fd` | PR 9514's merge | 151.9 s |
| `6b3e57c298` | main on 2026-12-23 | 81.4 s |
| `858c94c341` | the head of the open PR 9707 | 46.8 s |

So about half of the growth has gone since the merge, by merges not bisected here, and the rest is still on main. PR 9707 reads two analytic faces along a spline carrier through the identity cover, one rational piece per knot span, in place of the turn bound, and takes most of the time back on this row.

`germ_plane_torus_frame::a_general_pose_builds_to_its_volume`, built and run the same way beside other work: 600 s at `48ce8e0285`, over 1,713 s (stopped) at `cee484d9fd`, 658 s at `858c94c341`.

The nightly's rows below, and the contradiction instrument's, are not timed at its head.

The nightly's readings of rows whose results are cut along curved pairs, at ε 1e-12 (seconds; 12-20 is before the merge, 12-21 after it):

| row | 12-19 | 12-20 | 12-21 | 12-22 |
|---|---|---|---|---|
| `mesh::all reach_probes::crossing_rods_mesh_manifold` | 342 | 379 | 1363 | 1364 |
| `sweep::all cylinder_sphere_frame::a_ball_across_a_cylinder_wall_turned_chart` | 370 | 373 | 983 | 989 |
| `sweep::all germ_torus_components::a_ball_round_the_donuts_axis_passes_the_germ_mint` | 124 | 144 | 659 | 671 |
| `sweep::all germ_sphere_no_crossings::a_ball_scraping_the_tube_builds_through_a_cut_in` | 731 | 764 | 1470 | cut off at 1377 |
| `sweep::all germ_plane_torus_frame::a_general_pose_builds_to_its_volume` | 1192 | 1248 | killed at 1800 | cut off at 1631 |
| `mesh::all quadric_pair_sections::a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders` | 633 | 450 | killed at 1800 | killed at 1800 |

No verdict of these rows moved (the general pose was already red at 1e-12, on `RingHoming(Uncrossable)`: `work/green/main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a.md`).

## Where the time goes

Twelve stack samples of the donut row at `cee484d9fd`, taken over half a minute, all stand in `geom_brep::edge_wedge` under `dihedral::pair_contact_class` (`crates/geom-brep/src/dihedral.rs:1979`), called by `certify::edge_contact` (`crates/geom-brep/src/certify.rs:937`) from every certificate a boolean mints or re-takes: `topo::chord_join`'s attach, `combine::graft_solid`'s and `zip::fuse_by_joint`'s reattach. A marched cut's carrier is a spline, so two analytic faces along it take neither the line's nor the conic's cover and the class is carried by the adaptive turn bound (`WedgeWalk::covers`, `crates/geom-brep/src/edge_wedge.rs:967`), once per attach of the same edge.

## What it costs main

The nightly's 1e-12 legs stop at their 105-minute budget: on 12-22 shards 1, 2 and 5 of 5 stopped with 2,936 of 5,014, 2,982 of 5,006 and 2,954 of 4,983 tests run, so some 6,100 rows went unread at that ε, and each leg reports the rows it was running as failed (seven of them were filed as reds). On 12-19 every 1e-12 leg finished. This is not the whole of what grew: on 12-20, before this merge, shards 2 and 3 of 5 already stopped at the budget (3,383 of 4,897 and 4,062 of 4,913 run), on SCALAR's `every-foot-read-rebuilds-its-carriers-whole-cover-so-spline-sections-cost-doubled` and on what grew between 12-19 and 12-20. One of those is `a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`, 94 s to 617 s: PR 9591 lets its union build at 1e-12 where it stopped on a refusal, so it now pays for the whole build (`work/splice/the-microradian-drum-unions-sector-bound-reads-no-departure-at-1e-12.md`).

## Fix

Give two analytic faces along a spline carrier a reading that costs what the line's and the conic's cost: the identity cover over the carrier's knot spans (`crates/geom-brep/src/contact.rs:1586`, `conic_first_cut`), so the class no longer falls to `WedgeWalk::covers`. The open PR 9707 does this; if it lands, time the rows above again and close this on them. If it does not, that arm can land without the rest of it. Either way an edge attached again unchanged could keep the class it was read with, in place of a second walk.

No verdict should move but where the cover reads an edge the turn bound left unread.

Done when the donut row is back near its 42 s, the general pose near its 600 s, and the nightly's 1e-12 legs no longer stop at the budget for this cost.

Reproduce: `cargo nextest run -p sweep --ignore-default-filter -E 'test(=germ_torus_components::a_ball_round_the_donuts_axis_passes_the_germ_mint)'` at `48ce8e0285` and at `cee484d9fd` (default ε).

## 2026-12-23: what PR 9707 buys on an everyday pair (SECT orchestrator)

ball ∪ rod (`union` of a unit ball and `cyl(0.1, 0, r 0.3, z −2..2)`), default ε, opt 2, idle box, three fresh runs of each build alternated (SECT lane `sect/ball-cylinder-reprofile`): main `e2082bc52` 21.1 / 20.5 / 23.3 s, main with PRs 9957 and 9707 merged in 6.8 / 5.2 / 6.0 s. The operation asks `edge_contact` 52 times, on 16 distinct inputs. On main those calls and their wedge walks take about 7 s of it; with PR 9707 the same 52 take 0.27 s.

## 2026-12-24: with PRs 9707 and 10178 in main

Hosted probe 51518629069 on main, default ε, wall seconds on a hosted runner: the donut row 36.1 s, the general pose 490 s. Both are at or under their figures from before PR 9514 (42 s and 600 s, on another machine). What is left before closing is the third condition: read in nightly 51517239357, the first with both PRs, whether the 1e-12 legs still stop at their budget, and the 1e-12 rows of the table above.

## Closed (2026-12-24, PRs 9707 and 10178)

Nightly 51517239357 (main at b5f71c32d3) ran all five 1e-12 legs to their
end, the longest in 81 minutes, and its coverage job found every listed test
reported. The rows of the table, at 1e-12: the crossing rods 279 s, the
ball across the wall 270 s, the donut 128 s, the ball that scrapes the tube
268 s, the general pose 597 s, the ball against the turned donut 549 s. All
but the last are under both figures from before PR 9514; the last lies between its two.
The general pose is still red at 1e-12 for the cause it had before
(`work/green/main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a.md`).
