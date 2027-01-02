---
id: a-gathers-second-pass-asks-every-placement-of-the-first-again
kind: issue
title: A gather's second census pass asks every placement of its first again
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**What repeats.** `record_at_rest` (`crates/topo/src/census.rs:15603`)
runs the census again after a pass that recorded a touch or dropped one.
Each run's `backstop_instance_containment` (`census.rs:13736`) selects
its containers afresh (`census.rs:14018`) and places every vertex of a
pair it probes against the other solid
(`crates/topo/src/solid_contain.rs:1865`, `point_in_solid_faces`).

**Why the answer can't change.** A placement reads the body, the point,
the band and the tolerance, and never the contact records. The records
are all that differs between two passes of one gather.

**How often.** `kitchen_sink` over a box, with the at-rest exception
deleted: its second pass asks all 80 placements of the first, and all 80
answers are the same. The first pass spends 1.18 s on them and the second
0.38 s, of a drive of 4.0 s. These are one run with counters in.
`pin_in_bore` and `heat_sink` take one pass over the box, so they repeat
nothing. The `f64` pass repeats the same 80, for about 0.01 s.

**The cure.** `record_at_rest` owns a holder of the placements for its
loop. It borrows the body, so no edit can come between two passes, as
`FaceBalls` does for one sweep (`crates/topo/src/face_balls.rs:38`). A
later pass takes a held answer through
`geom_core::k_stats::replay_or_derive`
(`crates/geom-core/src/k_stats.rs:3216`), so it leaves the record that
asking again would. `record_at_rest` takes its census as a closure over
the records alone, so the holder has to reach the backstop through that
door. The saving is at most the 0.38 s, less the replay.

**Why it is parked.** PR 10267 changes the census that this would edit.
So do the ATTEMPTS pair walk and the deletion of the exception, and this
is best taken after all three.

## The price of the deletion, measured 2026-12-24

Seconds per `drive()` over one box, one variable boxed at ε/16: median
[range] of 7 interleaved rounds, 5 for `die_composed`. Every run
certified its one box.

| drive | main | exception deleted |
|---|---|---|
| `pin_in_bore#v37` | 0.37 [0.35–0.42] | 1.75 [1.69–1.79] |
| `kitchen_sink#v4` | 0.89 [0.82–0.98] | 4.00 [3.93–4.47] |
| `heat_sink#v7` | 2.62 [2.50–3.14] | 3.27 [3.15–3.33] |
| `measured_web#v6` | 0.59 [0.56–0.64] | 0.81 [0.78–0.83] |
| `die_composed#v18` | 10.97 [10.54–12.68] | 10.50 [10.22–12.67], no change that can be told from noise |

- **main** is `c0e1fe19f0`, which is before PR 10581.
- **Exception deleted** is `d0fd214c9e` with that main and PR 10581
  merged in by hand. That tree is on no branch, and the deletion's own PR
  takes the times again on its final tree.
- **The build** is an ordinary dependent's, at the workspace's release
  profile (debug assertions on), with no test feature. A test build turns
  on `read-pins-testing`, which derives each held value again to check
  it, so its times are too high.

## 2027-01-02: nothing blocks it

PRs 10267 and 10503 have merged, and the switch is deleted. The drive's figures above are from a branch of the
deletion in December and were not taken again.
