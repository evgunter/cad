# Review B of PR 9541 at 381ac4835a

**Verdict: APPROVE-WITH-FIXES.** The fold, `distinct` and the grown piece are sound as far as inspection and ~80k random probes reach: no wrong count. Two things should be fixed before merge: the 1e-12 result is misreported (all six ops of the fat torus stand down, not one), and `distinct` makes the walk refuse boxes it counted before.

## Findings
**F1. MAJOR · sure · DEMONSTRATED — at 1e-12 the (1, 0.6) torus builds no op, and the row is green with that half skipped.** Ran the 45° row at 1e-12 on the head (1134 s, passed): SKIPPED for all six fat-torus ops. PR body says one stop; the filed tang row says union at P3; the guard matches pose + ε < 1e-10 + error shape, no op. The P0 row's done-when is unmet for the fat torus at 1e-12. Hosted CI ran default ε only; 1e-6 locally passed, no skips.

**F2. MAJOR at walk level · sure · DEMONSTRATED — `distinct` refuses boxes the old walk counted as 2.** Old vs new `face_roots` in-process over sweep's torus rows: 1.38M calls, 40 old Some(2) → new None, 0 gains (38 in `germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint`, 2 in `a_drum_against_a_moved_donut_passes_the_germ_mint`). Each a Fold/Fold pair on one edge, fat enclosures after one narrowing. With 8 narrowings: 0 regressions. NARROWINGS doc false as measured. Pose level: both rows still pass (rung ladder absorbs, ~15k extra calls); slow set, so hosted CI never ran them. No difference elsewhere (geom-brep units, 110 SSI rows).

**F3. MINOR · sure · DEMONSTRATED — a simple crossing on a box edge at a cut along that edge still refuses.** Probe "edge ∩ cut": lines 334/397 None, circles 361/361 None. Cause: `fold_piece`'s `narrowed` gate; defeats REACH. Gate off: 0/151 and 5/127 None, no wrong count. Safe refusal; docs overclaim (module doc, README, `fold_piece`).

**F4. MINOR · sure · DEMONSTRATED — the rule that makes the fold sound is pinned by no test.** Removing "rays turn one way" in `Fold::about` leaves 27 rows green; probe then counts a touch on an edge Some(1) (3 in 1500). Also surviving: `contained_in(r)` in `Fold::read`, the off-cone check in `Fold::holds`, strict vs non-strict `inside`, NARROWINGS = 0.

**F5. MINOR · sure · BY-INSPECTION — the e2e row cannot tell intersect from subtract.** Through the centre T∩P and T∖P have the same volume; off-centre poses the row measured are in no test.

**F6. NOTE · sure · BY-INSPECTION** — `r3_reaches_end`'s slice walk shares `face_walk`, so reads the grown piece; body silent.
**F7. NOTE · likely · BY-INSPECTION** — degenerate (zero-width) box: a root on both coincident faces now merged by `distinct`; a count change; not probed.
**F8. NOTE, off-target · sure · DEMONSTRATED** — `pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound` fails at a fuzz seed; already filed under green; not this PR's.

## Claims
1 holds (interval-certified turns, homeomorphism, convex combination, containment). 2 holds. 3 holds (0 touches counted in ~40k probes). 4 holds for soundness; refusal arm is F2. 5 holds. 6 holds with correction F6. 7 holds for the five named mutations (joint rule pins `boundary_zeros`, unchanged by the PR); contract only partly pinned (F4). 8 fails on scope (F1). 9 partly fails (F3, F2 docs). 10 fails at walk level (F2).

## Style (Q1, Q3, Q4, Q5, Q6, Q7; Q8 outline only)
- Q1 sure: three narrowing loops for one job (`four.rs` `narrow` 64 until stable, `one_arc` `narrowed` NARROWINGS = 1, inline in `Fold::read`); drift is F2's cause.
- Q1 sure: `Fold::krawczyk` a third Krawczyk; `inside`/`misses` spelled twice; `meet` closure twice, again in `Box3::meet`.
- Q4 likely: `four.rs` cuts at shared `EXIT_CUT` with no fold or grown piece; EXIT_CUT's doc omits it; a class, not swept or filed.
- Q6 sure: NARROWINGS and REACH unguarded measured choices.
- Q5 likely: `distinct`'s doc says regions disjoint; code compares which face only.
- Q7 unsure: `Walk.folds` Option tuple doubles as a flag; `Region::Fold(usize, …)` indexes a side vector.
- Q2 unsure: census text "one caller, `one_arc_r3`"; `r3_reaches_end` also calls `face_roots`.

## Spec deviations
Reported: stall payload not renamed (filed); 1e-12 refusal (filed, misdescribed — F1). Silent: fat torus at 1e-12 builds nothing; off-centre poses untested; edge ∩ cut refuses; `r3_reaches_end` change; ℝ⁴ sibling.

## Rubric
Idiom/structure 3; test quality 3; doc/comment honesty 3.

## Executed
Hosted run confirmed; 27 unit rows; 13 env-switched mutants; line and circle probes ~40k each over 10 seeds, old vs new; old-vs-new log over geom-brep units, 110 SSI rows, 59 of 60 sweep torus rows; 45° row at 1e-6 and 1e-12; narrowing 1 vs 8 on the two affected rows.
