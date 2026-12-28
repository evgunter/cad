---
id: an-arc-held-pairs-new-refusals-at-interval-and-at-a-coplanar-touch
kind: issue
title: the re-posed curve_pair readers refuse where the base answered rightly: the circle door's basin at Interval (a centre-held ellipse's too), a small ellipse 30 eps off an arc-held one
status: open
opened: 2026-11-23
priority: P2
cost: M
refs: [an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre]
---


Left by `oneround/conic-pair-readers`, which re-posed `curve_pair`'s
readers of where a conic is from its stored point. No reading is wrong;
these are refusals where the base answered rightly, measured on the two
ladders under `analysis/oneround/conic-pair-readers/`.

- **The circle door's `curve_pair_pose_basin` at `Interval`**, and centre-held ellipses with it. On the unit's ladder (`analysis/oneround/conic-pair-readers/ladder.rs`), the readings right on the base and refused on the head at `Interval` are, by refusing row, with twins `20ε` apart (`analysis/oneround/conic-pair-readers/ladder/join-base-head.txt`): at 1e-9, `curve_pair_pose_basin` on the circle door 64, `curve_pair_pose_level_arc` 4 and `curve_pair_walk_pair_gap` 2 (70 in all); at 1e-12, basin 177 and `level_arc` 4 (181). On the unit's ladder every one of them is past the session box, and in the box, with the seam at the anchor, the head refuses nothing the base read rightly. That is true of the ladder's poses, all within 3 m of the anchor, and not of the box. The review's counts on the first head were 103 and 245 on basin, 27 and 42 on `walk_pair_gap`, 2 and 2 on `level_arc`. The loss is the circle door's polish basin. The line door's `curve_pair_pose_level_arc`, which this row named first, loses next to nothing: it refuses where the base also refused or read wrongly. The loss is not only the placement class. The review's probe (`analysis/oneround/conic-pair-readers/review/probe_window.rs` on PR 7543's review branch, `review/out/window-{base,head}-1e-12.txt`) reads a unit circle across an ellipse through its point at ε 1e-12, `Interval`. An ellipse held at its **centre**, semi-axis 100 m, θ = 0.5, goes from `Ok` with one meeting on the base to `curve_pair_pose_basin` on the head. An arc-held one of 10 m at θ = 2 goes the same way. Both are far below the regression floor. The likely cause, not bisected: `Window::holds_only` at `Interval` now reads the parts it used to pass over (`reaches`, PR 7543's fix of a wrong answer), and the basin meter refuses the extra parts. A refusal, never a wrong answer; but a centre-held verdict newly refused is a regression this row schedules, banded P2.
- **`Unsettled(Tangency)` for a small centre-held ellipse `30ε` off an
  arc-held one in its plane** (the suspects' family F, `clear±30`): every
  such pose refuses at both ε, where the base answered 14 (1e-9) and 45
  (1e-12) of 96 `apart` poses rightly (and 21 and 87 of the meeting ones
  wrongly). The coplanar subdivision now reads the big ellipse's level
  from its anchor (`Conic::level_at`), which resolves the near-touch the
  base's rounding hid; whether the touch rows can split it is not read.

## In the box, refused where the base read rightly (2026-11-23, PR 7543's delta read)

The delta read of PR 7543 (`analysis/oneround/conic-pair-readers/delta-report.md` on `oneround/conic-pair-readers-review` at `33e51ba6d`, m4) found three groups in the box, the seam at the anchor, that the base read rightly and the head refuses. Each is a refusal, not a wrong answer. Counts are against the base, as that read measured them:

1. **The circle door's basin at `Interval`, far along the arc.** On the reviewer's wall ladder (`review2/ladder_wall.rs`, the anchor 950 m along the arc's tangent from the box's centre): 22 readings at ε 1e-12, none at 1e-9, none at `f64`. All are `curve_pair_pose_basin` on the circle door, the 20ε twin the base read apart, at 1,500 and 1,850 m of arc on fat sections from `a` = 1e3 to 1e9.
2. **Family F's apart twins at `f64`**, on the suspects' harness (every pose within 3 m of the anchor): 13 at 1e-9 (`a` ≥ 1e8) and 51 at 1e-12 (`a` ≥ 1e5), on `Unsettled(Tangency)`. This is the second bullet above, recounted on that read's base.
3. **One meeting of family G at `f64`** (two arc-held ellipses across planes): ε 1e-12, `a` = 1e5, on `curve_pair_pose_basin`.

**Group 1 against the edge certificate's limit** (2026-11-30, re-taken on PR 7543 merged with main at `812374b83`, against that main with the rows copied in). An edge description certifies only where limb 2's bound (`ssi_hull_sup`, about 5e-16 to 1e-15 of the semi-axis) clears the band; past it the minted edge refuses on `AnalyticRung3Refusal::KernelLimit`, and the largest cone section any door built at 1e-12 was 1.01e3 m (`analysis/oneround/conic-suspects/task3.md` on `oneround/conic-suspects-probe`). Of the wall ladder's 1e-12 readings on the fat sections at `a` ≤ 1e3, one moved from right on the base to refused on the head: the circle door at `Interval`, `a` = 1e3, θ = 1.0 (300 m of arc), γ = 90°, the 20ε twin, on `curve_pair_pose_basin`. The base's `Interval` lane read that pose apart at 20ε and at 0 alike, so its 0 reading, a true meeting, was wrong; the head refuses both. Its `f64` lane reads both rightly on both trees. The other 21 of the 22 are on sections from `a` = 1e5 up, two decades past the limit. That section is itself past the limit: `analytic_edge_limbs` on its own plane and cone, over that pose's span at 1e-12, refuses on `KernelLimit` at `f64` (cone, bound 2.15e-12) and stalls at `Interval`, as it does at every pose of the `a` = 1e3 and 3e3 sections on this frame; only `a` ≤ 3e2 certifies, where no reading moved. **So no reading of group 1 lies on an edge the kernel can mint at 1e-12**, and there is no body to build.

**Reachable through a door, by the tree.** Nothing caps an arc-held conic's size:
- `Curve3::representability_margins` (`crates/geom/src/curves.rs`) bounds an ellipse's semi-axes from below only;
- `carrier_resolution::resolution` charges about `u·a` into margins and refuses nothing;
- `plane_cone_section` mints these sections at any size.

Validation's census reads two faces' edge pairs through `curve_pair::meet` (`topo/src/census.rs`'s `shared_run` and the witness pairs, through `census/curved.rs`'s `interiors_meeting`). It does so at `f64` on every validate, and at `Interval` in the editor's interval replay (`editor-core/src/eval/mod.rs`). A body with such an edge beside another edge standing as the twin does would have its validation refused where the base certified it. No construction found today builds such a pair as edges of one body; that is not shown either way. Reported to the orchestrator for Ev under PR 7140's standing condition.

## Right on main, refused on the head, in the box, at three ε (2026-12-01, PR 7543's delta2 pass)

Re-taken on PR 7543 at its delta2 pass (`Over` on the height's own extremes, roots posed from the belly, 27 refusals answered), against main at `812374b83` with the rows copied in. The harnesses are the unit's ladder, the wall ladder and the suspects', at 1e-6, 1e-9 and 1e-12. In the box with the seam at the anchor: 0 wrong and 0 right→wrong at every ε. What main reads rightly and the head refuses, one line per group, with the rung that refuses:

- **1e-6: none.** The arc-held rows' two small-ellipse twins (`a` = 1e9 thin, 0.3 m and 5 m, `Interval`, listed `UNREAD` on `Tangency` at the delta2 read's head) now answer, and are off the list.
- **1e-9, suspects' family F (a small ellipse `30ε` clear of the arc, both orders), `f64`, 13 readings, `Unsettled(Tangency)`:** fat `a` = 1e8 and 1e9, thin 1e9, at 0, 0.3 and −3 m.
- **1e-12, suspects' family F, `f64`, 51 readings, `Unsettled(Tangency)`:** fat from `a` = 1e5, thin from 1e6, to 1e9, at 0, 0.3 and −3 m.
- **1e-12, suspects' family G across planes, `f64`, 1 reading, `curve_pair_pose_basin`:** thin `a` = 1e5, 0.3 m.
- **1e-12, the wall ladder's circle door, `Interval`, 22 readings, `curve_pair_pose_basin`:** fat `a` = 1e3 (1), 1e5 (6), 1e6 (3), 1e7 (3), 1e8 (6), 1e9 (3), the 20ε twin. Main's `Interval` lane reads each twin apart at 0 as well, where the pose meets.

**Reach through a public door: the count inside the limit is 0 in every group.** An edge certifies only where limb 2's bound clears the band (`KernelLimit`). The largest cone section any door built is about 1e6 m at 1e-9 and 1e3 m at 1e-12 (`analysis/oneround/conic-suspects/task3.md` on `oneround/conic-suspects-probe`).
- F at 1e-9 starts at `a` = 1e8, and F and G at 1e-12 start at 1e5: two decades past the limit at each ε.
- The wall ladder's one `a` = 1e3 reading lies on a section `analytic_edge_limbs` refuses at that pose (above).

So no body through a public door reaches any of them.

## The point walk's per-piece speed answers 48 listed poses (2026-12-16)

`Curve3::point_walk` now levers each piece at its own speed, not the whole carrier's (`work/embedgate/a-carriers-point-walk-levers-every-piece-at-the-whole-carriers-top-speed.md`). After that change, 48 of `arc_held_rows`' `REFUSING` entries answer, and they are off the list. Each was on `curve_pair_pose_basin` (`TIP`). They are the thin ellipses at `a` = 1e6 and 1e9, 0.3 m and 5 m, at `f64` and `Interval`, under "circle across" and "piercing line", at each of 1e-6, 1e-9 and 1e-12. All eleven rows are green at all three ε.

A further 31 entries answer and are off the list as well. All are on `curve_pair_pose_basin` (`TIP`), in the slow-set rows `two_arc_held_ellipses_through_one_point_meet` and `two_thin_far_arc_held_ellipses_across_planes_meet`, which the default filter skips:
- "two across planes" (`a` = 1e6) and "two across planes, slow" (`a` = 1e9), at 1e-6, 1e-9 and 1e-12;
- "two in one plane", at 1e-6.

They answer in each of six repeated runs at 1e-9, so this is not a flip between runs. All thirteen `arc_held_rows` pass at all three ε with the slow set included.

**The counts above on `curve_pair_pose_basin` were taken before two conics across planes were read
by either way** (PR 11110, `curve_pair::by_either_way`): where the first way refuses, the other now
answers if it can, so those on the circle door and family G are to be taken again.
