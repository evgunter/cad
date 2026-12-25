Reviewer B, PR 10814 at 96e8b19c81 (2122ea73e3f, then main at bd8aaf0daa).

**VERDICT: APPROVE.** Nothing to fix. You can merge on the hosted run's green.

**1. The `arc_held_rows` red. The author's cause is right, measured at ε 1e-6 on both poses (0.3 and 5 m of arc).**
- The walk used to refuse with `Tangency` on short pieces of the small ellipse near ±1.5 to 1.9 rad. Its arc is (-1, 1). Every refused piece printed lies off the arc, so passing over them is right.
- On the arc it now finds one crossing, and that is the right one: it agrees with the row's own Newton solve to 1e-9ε or better. The other root is off the arc.
- At `Interval` the pair now answers, within 1e-9ε of that solve. Two that stand 30ε apart still meet nowhere, at both scalars.
- At `f64` it refuses on `CarrierRead::Straddle`, at the far ellipse's foot. **That does not come from the walk:** I asked the far ellipse directly about the Newton solve's own point, which no subdivision placed, and it refuses the same way, as does the point the pose is built through. So `FOOT_REACH` is the right reason for the two entries, and taking the two `Interval` entries off is right.

**2. The renames and the slow list.** `whole_rows` and `ray_order_rows` are names only. The two slow-list entries name tests that exist. I did not time them.

**3. What main brought since b958cb7f661.** The merge equals the automatic one. One change reaches this PR's readings:
- Two arcs of one conic now show their shared run by its length (`curve_pair/arcs_run.rs`), and no longer by a witness point. `touch_arc::about` answers `Along` on that run. It asks about whole carriers there, since two that are one curve are nowhere clear of each other, so the run is the whole turn and the answer is as before.
- PR 10984 is this: it reads the on-carrier gap over a box by both ends of the sup speed. It does not touch the foot, `Parting` or the corner reading.
- The rest in `census.rs` and `records.rs` is a rename (`alone` to `only_runs`), and `foot_is_nearest` is now public. The other changes (`injective`, `pcurves`, `region`, the pair sections) are not read by corners or touches; I went by the file list for most of those.

**Ran on 96e8b19c81:**
- Straight corners: 15,114 of 15,114 right. F1 poses: 0 wrong.
- Body survey, 11,994 draws over six seeds, four of them with vertices off their curves: 0 wrong, and every reading identical to 2907b7e3b8b.
- topo: `arc_interiors`, `ray_order`, `touch_arc`, overlap and `edges_meet` rows at the three ε, 159 pass at each; 252 more census, `records` and `sectors` rows at 1e-9.
- geom-brep: `arc_held`, `far_pass`, `whole_rows` and `arcs_run` rows at the three ε, all pass; with `one_curve`, `two_arc` and `kind` rows as well at 1e-9 and 1.37e-12 (82 at each).

**Not checked:** the full suites on this head, other crates, clippy, gates, docs. Unchanged from before: a vertex off its face's plane by less than ε. A hosted slow run will still show main's five red rows from my last report, unless main has mended them.

