# PR 11224, at 004f7ce526 (main 590ae90d2c)

**Verdict: NOT-MERGEABLE-AS-IS.** I found no wrong answer: soundness held in everything I tried. But "every pose that builds on main builds here" is false. One class is lost through a gap in this PR's own new code, and a rarer one through the cell budget.

Probes, planted faults and raw results: branch `<probe branch>` at <sha>, folder `<probe folder>` (its README has the commands). I saw no other review's material. The PR's branch has since moved to f1134c40fc, which I did not read.

## MAJOR

**M1. Slim tori against spline walls refuse where main builds.** `crates/geom-brep/src/pair_section/winds.rs:292-298`, used by `spline_implicit/cells.rs`, `Enclosure::winding`.
- Shown by run: Barrel with Torus(1.01906, 0.01424), seed 60, builds on main (U: f=8 e=18 v=12). Here it refuses `Carry(Winds(Unseparated))` in U, I and BA at 1e-6. U also refuses at 3e-6, 3e-7, 1e-7 and 1e-8, and builds at 1e-9. All 12 small jitters of it at 1e-6 are lost too.
- It is a class. Over 60 random unions of a barrel, twist or lofted cylinder with a slim torus at 1e-6, main builds 27. Here 6 of those refuse this way (4 barrel, 2 lofted cylinder), and 1 pose is gained.
- Cause, by reading: a long span's window has a hull that reaches the torus's core. `Channel::beside` is what rescues long windows, and it returns `false` for a core. The PR met this problem on the axis (rod through a barrel) and cured only the axis.
- Cure: read the core from the parts as well (each part's `(ρ−R, h)` rectangle, and whether they lie in one half-plane there; the walk argument needs restating for that), or halve the span when the winding refuses. Add a row on seed 60's pose.

**M2. Some poses now run out of cells.** `ssi/exhaust.rs:98` (budget 200 000), through limb 3's narrower tube.
- Whole Boolean: Torus(1.1838, 0.3379) with Cyl(0.47696, 1.48361) at 1e-9 (`JIT=0.3 spin 30 45`). Main builds all four operations. Here all four refuse `CellBudget`, near the origin as well.
- Sections alone, near-tangent: main carries and this head refuses 9 of 350 seeds at 1e-9 and 11 of 480 at 1e-6, against 1 gained. No loss in 560 general-position seeds at 1e-9, or in 49 near-tangent ones at the least ε (1.37e-12).
- Mechanism, measured on the 1048 seeds both builds carry: the narrowest tube is half main's on 92, and those spend 1.54× the cells in the median and 3.12× at most. The lost seeds I looked at used 112 000 to 197 000 cells on main.
- The PR says limb 3 "clears by less on long spans", but not that this loses poses. The row calls it a regression (`work/sect/a-fitted-section-holds-a-span-for-every-step-of-its-march.md:75-76`).
- Cure: on `CellBudget`, halve and try again as an undecided tube does, or take the wider rung that shorter spans would allow.

**M3. Cost at 1e-6 is worse than the PR says, over more poses, and for another reason.** The PR names two dearer poses, at most 2.15×. CPU seconds with my sweeps paused, two runs each, volumes off:

| pose | ε | main → here | ratio |
|---|---|---|---|
| Barrel ∪ slim Cyl (seed 2) | 1e-6 | 1.3 → 5.4 | 4.1 |
| Barrel ∪ Cone(0.41, 1.19), ordinary (seed 42) | 1e-6 | 0.65 → 2.5 | 3.9 |
| Twist ∪ Ball, near-tangent (seed 15) | 1e-6 | 0.47 → 1.3 | 2.8 |
| LoftCyl ∪ slim Ball (seed 40) | 1e-6 | 0.84 → 1.4 | 1.7 |
| Twist − slim Cone (seed 70) | 1e-9 | 4.95 → 8.8 | 1.8 (instructions only 1.03) |

- Callgrind on seed 42: 6.1 → 24.3 ×10⁹ instructions. `Enclosure::first_on` (`cells.rs`, long windows cut down to a rung) goes from 1.8 to 20.0. The certificate falls from 2.0 to 1.7. So the reason given, "the certificate refuses several times", is not the reason here.
- In total, 1e-6 is dearer (800 → 1023 s over 240 operations, loaded machine), 1e-9 is cheaper (1316 → 935 s over 280) and the least ε is about 4× cheaper.

**M4. The gate never ran on this head.** The branch conflicts with main in `crates/sweep/tests/a_ball_and_rod_boolean_reads_what_its_doors_keep.rs`. The hosted "merge ref" check is red at 004f7ce526 and still at f1134c40fc. I found no CI run for the branch, only probes: ed971ca18d failed, and 61544a27c8 was still running when I looked. The PR says honestly that its suites are unfinished, and that its figures predate its last merge of main.

## MINOR

- **m1.** Seed 51 at 1e-6 and 3e-6: LoftCyl with Cyl(0.00573, 0.84086). Main builds all four operations; here they refuse `Escalated Coincidence(Section, Moot)`. 5 of 12 small jitters are lost, and it builds at 3e-7 and 1e-7. Cause not traced. It breaks claim 3 as well.
- **m2.** `crates/geom-brep/src/ssi.rs:182-184`: the doc of `SSI_FIT_DEGREE` cites `fit::Shape` and a lower degree beside some walls. Neither exists.
- **m3.** `crates/geom-brep/tests/review_m5_pr7b_ssi.rs:~92` says 1.16e-8 m at 1e-6; the assertion at line 128 holds 4.15e-8.
- **m4.** `crates/topo/tests/fixture/mod.rs:141` cites `fit_branch`, which this PR deletes.
- **m5.** `ssi/fit.rs:261-268` (`misses`) measures against the march's samples, only at the samples. The row asked for the miss against both surfaces between the knots, and the PR does not say it departs. The certificate still judges between them, so this is not a soundness fault.
- **m6.** Nothing I ran bounds the widening in `topo/src/injective.rs` from above: at 1000 bands instead of one, all 668 `injective::presentation_rows` pass. With no widening, `the_piece_reaches_a_side_whose_face_stands_off_the_edge` goes red.
- **m7.** `certify.rs:2136` (`shortened`): with it switched off, the 108 unit rows and the 18 `m5_pr7_ssi` rows I reached stay green.

## NOTE

- **Older than this PR:** `topo/src/boolean/edge_join.rs:2001`, `t1 − T`, can round one ulp short, and `PeriodicNurbs3::admits_view` then refuses with `DescriptionUncertified{PeriodicView}`. Over jitters of one pose main failed 5 of 42 and this head 4 of 42. Seed 23 (I, 1e-9) is lost to it and seed 22 (I, 1e-6) gained. I did not count it. It deserves a tracker row.
- **Gains:** many `wall` → `met` volumes. Seed 57 (Barrel, slim Cone) builds at both ε and seed 9 (Cone, Cyl near-tangent) at 1e-6, where main refuses.
- Some volume readings are 2 to 3× slower on loaded runs (seeds 33, 45, 66, 68, 70).

## The claims

1. **Soundness: held.** Branch counts agree on all 1048 sections that both builds carry (cylinder, sphere, cone and torus pairs, half of them general and half near-tangent). No panic in any sweep.
2. **Enclosures: held for soundness.** Dropping a Bézier point from limb 3's boxes turns 7 rows red. Ignoring the side, or accepting any part's side, turns 1 red each. I found no wrong winding number, but see M1.
3. **No loss: false** (M1, M2, m1). No `Met` volume was lost in 548 compared operations (240 at 1e-6, 280 at 1e-9, 28 at the least ε).
4. **Volumes: held.** Cone ∪ cone by a line quadrature that reads no section: 4.1813507983 ± 1e-9. At 1e-6 main is off by 5.6e-11 and this head by 2.3e-10; ε times area is 2e-5. At 1e-9 the two agree to 1e-13. The disagreement is harmless. Other poses: my reference is only good to about 5e-6 at its usual setting, which checks 1e-6 but is coarser than most 1e-9 pads. Refined on four seeds, it moved to within 5e-7 of both builds.
5. **Refinement ends: held**, always typed. No halving on a limb-3 refusal: 1 row red. Halving everything: 3 red. `CellBudget` is not halved on, which is M2.
6. **Readers: no fault found.** I read `spline_plane`, the trim and loop-turn readers, mesh's chord counts and step-import's recognisers. They are per edge or bounded by the hull. This is mostly reading.
7. **Tests: mostly held.** Faults that go red: placement tolerance, cut-end spans, node grading (2 ways), halving (2), boxes (2), winding side (3), no widening. Reading the samples off their place makes `a_far_quadric_pair_certifies_where_its_coordinates_resolve_the_march` run past 270 s instead of 4 s, so it is caught only by a timeout. A miss read along the branch instead of across it fails 5 `m5_pr7_ssi` rows, which I did not each confirm green without the fault. Not caught: m6, m7. By reading, the volume guards still tell a body one part off, and no longer notice a pad that grows.
8. **Cost: false at 1e-6** (M3). I could not test the barrel and torus reason on the PR's own pose, since its placement is not given. My own barrel ∪ torus costs 0.82× main.
9. **README C1 and C3: accurate, no new rule.**

**Deviations.** Told: looser pads, limb 3's margin, and the re-worded regression clause (backed by the log ruling of 2026-12-25). Untold: m5, and that the narrower tube loses poses.

**In use.** Same doors, same types, nothing new for a caller to learn. Fine ε is clearly better. At 1e-6 a caller with lofted walls may wait longer or meet a refusal that no setting mends, and `Unseparated` ends in "not yet".

## Ratings

- **Idiom and structure: 4.** The place, judge, halve loop is clear, but there are two copies of the grading.
- **Test quality: 3.** Most faults go red, but the slim-core class, the widening's upper bound and `shortened` are open.
- **Honesty of docs and comments: 3.** The body is frank about what is unfinished, but its no-loss and cost statements are wrong and three comments are stale.

## Style

Exercised: Q1 to Q8. The first two matter most.

- **Q4/Q5, `winds.rs:27-31` and `292-298`** (sure). The module doc explains why long pieces need the half-space reading, then excludes the core in one clause without saying what a long piece there does. A header that names a problem for one of two channels probably hides others: look at each `match self` in this file.
- **Q1, `ssi.rs:2894` and `ssi/ends.rs:900`** (sure). Two `graded` functions do one job: chord lengths, `node_grades`, `refine_knots`, the same refusal string. One works in space and one in the chart. The prose on when to grade is also written twice.
- **Q1, `carrier_image.rs:1397` and `geom/src/curves/periodic_nurbs.rs:588`** (likely). Two Greville functions, clamped and cyclic. Beside them `cyclic_solve` (`periodic_nurbs.rs:621`) stands near the banded solver in `curves/banded.rs`. Three more `greville` helpers sit in test rows, so this is a class.
- **Q6, `ssi/fit.rs:54` (`MISS_FALL`), `CUT_SPAN`, `LOOP_SPANS`, `FIT_MISS`** (likely). These are measured choices, and I saw no register that takes the measurements again. The PR removed one constant for exactly that reason.
- **Q3, `spline_implicit/node_rows.rs`, windows `<= 360`** (likely). The bound moved from 200 to 360 because the measured count did (325). It separates from the fault's 408, but narrowly, and the next change of spans will move it again.
- **Q3, `node_rows.rs`, the hand-made `TubeStraddles`** (likely). The second half of `a_node_the_reading_cannot_account_for_reads_as_a_tangency` feeds a built error to `crossing_refused`. The comment says no wall measured raises it, so it tests a mapping and no longer a pose.
- **Q4, leftover cubic wording** (sure for the first, likely for the others): `stated_curve.rs:31` "periodic cubic", `ssi.rs:649` "marched polyline", `ssi.rs:1288` "refused the cubic through". Look for "cubic" and "polyline" across `ssi`.
- **Q4, `m5_pr7_ssi.rs:5088`, `stored_knots`** (likely). Its doc describes the old one-knot-a-step fit.
- **Q7, `ends::node_grades`** (likely). It builds its list by pushing in nested loops and reads `add.last()` across the two ends. That is harmless today and hard to see as harmless.
- **Q2/Q8, long doc lines** (sure): `fit.rs:27`, `ssi.rs:738`, the `SSI_STEP_DEVIATION` doc in `march.rs`, `winds.rs:36-37`, `pair_section.rs:~3038`. Sentences were spliced in without re-wrapping.
- **Q7, `COVERAGE_CELLS_PER_BOX`** (unsure). Raising a cap from 1024 to 4096 because boxes grew longer suggests it should follow the box's length.

## Not checked

- Whole suites, any sweep-crate test, mesh and step tests. In topo I ran only `injective::presentation_rows` and `interior_cuts`. With no widening, about 170 of the 668 presentation rows were not reached.
- `m5_pr7_ssi` and `review_m5_pr7b_ssi` were run only in part. `a_hyperbola_along_its_asymptote_pairs_its_branches_right` passed 170 s with no fault planted; I did not compare it with main.
- The cut-in fault aimed by a plain mean stayed green on the rows I reached, before a timeout.
- At the least ε: 28 Booleans and 49 sections only.
- README C4 to C11 not read in full. The test build's repeated held reading was left as it is; my poses ran in release.

