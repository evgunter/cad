# Review of PR 10657 at 05a85f385b, against merge base a21e4c18c0

**Verdict: APPROVE-WITH-FIXES.** 1 MAJOR, 5 MINOR. I found no wrong inside or outside at any scalar. But a query over a box of points now refuses where main answers, one lint gate is newly red, and one of the PR's "not yet explained" reds is its own.

## Findings

**MAJOR 1. Over a box of points the near read refuses where the full read answers (claims 5 and 2).** Demonstrated.
- Where: `clear_of_left_out` (solid_contain.rs:3242) enters an edge to a left-out face as `clear`. If that makes all of a read face's edges clear, the face goes to `crosses_by_turn` (4682, with `?`) or `wall_crosses_by_turn` (4765). Over a wide box the turn escalates (`SolidPointRead::Winding`) and nothing falls back to the walk. The full read does not have the edge as clear, takes the in-face walk and answers.
- Repro (below): a box of points in a spool's bore, radius 0.5. The full read answers `Out` at x ± 0.01 and ± 0.03; the near read refuses. 8 of 16 poses lost, none at ± 0.001.
- Random Interval oracle: 18 lost in about 32,000 queries, 16 seeds. With `clear_of_left_out` disabled, the seeds that failed lose none, and answer 80 more boxes than now (850 against 770). So the entry is right geometrically, and the route it opens is what refuses.
- It contradicts "Where reading every face answers, this answers the same" (body) and solid_contain.rs:1953. The body allows only the inside-out exception. The PR's own Interval row uses boxes of ± 1e-4 at most, so it is unlikely to see this.
- I did not find a drive that loses a certified leaf by it. It is a lost answer, never a wrong one.

**MINOR 2. The gate `any-climb-pins.sh` is red here and OK on the merge base.** Demonstrated on both. The marker at solid_contain.rs:2165 now stands over `let mut pass = || {`, and the `climb` is a statement inside it (2167). The body does not mention it.

**MINOR 3. One unexplained editor-core red is the PR's.** Demonstrated: all five run on both trees, same build settings.
- `a_turned_discs_union_refuses_on_the_widened_copy_in_the_boolean` passes on the merge base and fails here. Main refuses `ShellWitnessExhausted` at `EdgeFacePose::Disc`. Here the union refuses later, `Escalated` at `SeamWedge`. I read that as the point questions now answering (inference). The row and its header need re-cutting; it is a slow row, so the nightly goes red.
- `a_nodes_values…`, `a_filleted_box…` and `three_sections…` fail on main too. `axis_projection` aborts on both; here it is a stack overflow at opt 0, and it passes with a 128 MB stack.

**MINOR 4. The tilted-cut drive: which two leaves, answered.** Demonstrated.
- Lifts [-0.11875, -0.1125] and [-0.1125, -0.10625], next to the witness. Main leaves both `budget … undecided`; here they certify. At f64 both ends of each have the witness's cells (s1 f10 e24 v16). A third leaf moves from budget to parted.
- Not the cause: the F66 scope, the given role, or the `clear` entry. Undoing each one keeps 20/44/63.
- Main's row is already red at its second assertion: (18, 31, 15) against the pinned (18, 33, 13). The body does not say so, and both pins need moving.

**MINOR 5. A third kind of refusal goes, unreported, and it depends on the frame.** Demonstrated.
- A point 9ε above a brick's face and 9ε past its side refuses on both reads. Turn brick and point 45° and the full read still refuses, while the near read says `Out`. The offset along x is then 12.7ε, past the 12ε pad.
- `Out` is right (the point is more than Kε away). But solid_contain.rs:1937, "cannot hold the point … or in band of it", is false for the readings in use, which band elevation and in-plane distance separately.

**MINOR 6. Four new sweep rows cost more than the fast set's 0.25 s bar.** Best of 3, alone, opt 1, on a loaded box: 0.60 (`…_over_a_box`), 0.52 (`a_cut_reads…`), 0.34 (`a_question_reads…`), 0.25 (`…_as_the_full_one`). None is in the slow set.

**NOTE 7.** The hosted gate checked nothing at this head: draft PR, "gate ok" is green with lint, test and interval skipped.
**NOTE 8.** Refusal reasons can change in a drive. A rod in a plate's bore, half-width 0.08: 2 leaves refused as parted here, 12 on main, some as `flip_crossing`. Neither certifies any.
**NOTE 9.** Brief correction: the ledger row is F66. F65 is SCALAR's.

## The claims
1. **No face wrongly left out: held at f64.** My oracle aims schedule rays at vertices, edges and tangent points of planes, cylinders, cones, spheres and tori, offset 0 to 17ε and beyond, on 53 bodies (lofts, a swept elbow, voids, two lumps, a two-lune ball) in 4 poses, up to 300 m out, sizes 0.01 to 30, ε 1e-6, 1e-9 and 1e-12. About 80,000 queries: no case where both answer and differ. A no-cover face refuses (PR row). Exception to the wording: finding 5.
2. **Clear edges:** right geometrically, costs answers (finding 1).
3. **Beam: held.** 2M random beams with zero, 2^-40, subnormal and sign-changing components and four starts: no member missed. Infinite brackets prune nothing.
4. **Stale index: held.** Every `AtRestBody` and `OverBase` maker read. Test builds re-derive a held reading and assert it equal (`replay_or_derive`), so the suites check this. Threads by inspection only.
5. **Same answers: false over boxes (finding 1).** Full reads are identical to main's (1,296 points, text-equal). No near/full difference in the ε 1e-6 Interval, Dual64, Sym<f64> or Sym<Interval> runs. About 65,000 members of answered Interval boxes read at f64: none disagrees.
6. **Drives: held where I looked.** 164 drives, same leaves, splits and reasons as main (step indices aside): moving and swelling rods, blind holes, a ball, a ring torus, a spline prism, two-boolean documents, tangent and pad-edge poses. Many refuse on both. Every certified leaf had the witness's cells at both ends. The F66 argument reads sound: a pass over a box decides for every member.
7. **Side at infinity: held, by inspection.** `plus_v_errors` pushes a finding on every path that is not `Out`. A move and a `⊔` carry it.
8. **Mutants** (17 variants, one build). Red in the PR's rows: no pad, half pad, 0.8 pad, a box dropped, every face read, clear entry off, pass logged, no start bound, a point's low corner, a stale moved index, and the representative dropped on a ray or at the point (the body lists that as not yet shown).
   **Survive every PR row:** ring boxes with no pad (my oracle catches it: `OnBoundary` read as `Out`); the origin's low ends for its brackets (mine catches it); the direction's low ends (nothing catches it; schedule directions are near points); the role not given (disclosed).
9. **Numbers.** My plate, release, no assertions: 24 holes 461M to 399M (-13.4%); 99 holes 1,825M to 1,595M (-12.6%). The body says -18% and -14%, against an older main. The box pass is 24M, as stated. The point questions were 247M on main.

**Ratings.** Idiom and structure 4: `Indexed` makes body-with-wrong-boxes unwritable; the two modes inside one function cost a point. Test quality 3: the near/full differential is the right instrument, but its boxes are narrow, its tallies are unasserted and a ring-pad mutant survives. Honesty 4: the body is frank about what is unrun; "answers the same" and the list of lost refusals are wrong.

**Deviations the PR does not report:** findings 1, 2, 5 and 6, and main's second tilted-cut pin.

## As a user
Through the public crates: a 25-hole chain gives the same body as main to the bit (1.17 s against 1.42 s, one run each). 407 random curved booleans in chains of up to 3 give the same cells, vertex bits or error text on both trees. Scope: public `point_in_solid` on a finished body still reads every face.

## Style
Exercised: Q1 to Q8. Most important first.
- **reduce.rs:237** (sure, Q4): "Production entries always pass `SweepKnobs::default()`" is now false; production passes `SweepKnobs::over`. A struct of test knobs now carries production's index.
- **glue.rs:603** (sure, Q4): the argument cites the sweep boxing every face through `reduce::face_tree`. Production no longer goes there. The conclusion still holds.
- **solid_contain.rs:1411** (sure, Q4): "the side-at-infinity reader casts no ray at a selection holding one" is false for a selection with boxes. Same class: `uncrossable`'s "raises it on every ray". I would search for other prose on "every ray" and "every face".
- **solid_contain.rs:2188, 2204, 2216, 2251** (likely, Q1/Q7): `point_in_solid_faces` branches on `reads_near()` four times, so two algorithms share one body. The refusal arm exists twice, in the pass and after the rays.
- **solid_contain.rs:1918-1960** (likely, Q2): about 40 lines argue soundness and are restated at `FaceBoxes::holding`, `along`, `clear_of_left_out` and in the body. The false sentence of finding 5 lives there.
- **a_points_side…rs:192, 216** (sure, Q3): the tallies are printed, never asserted, so a run where all refuse passes. The inside-out exception (172) keys on a name suffix.
- **face_boxes.rs:292** (likely, Q7): `BoxReads` is a table of function pointers so that a `Decide` door states no `Bounds`. It reads as a way round the bounds gate.
- **solid_contain.rs:1652, 1913, 1994** (unsure, `[simple.checks]`): test-only counters in the walk, one number summing faces and loops.
- **bvh/ray.rs** (likely, Q5): the corner-by-corner argument stays on `Ray::slab_enter`, while the arithmetic is now in `run` and `Beam`.
- **solid_contain.rs `RayFaces::geo_of`** (unsure, Q7): a linear scan, asked once per edge of each read face.

## Ran, and could not
- Clippy `--all-features --all-targets -D warnings` on bvh, topo, sweep: clean. Fast sets: bvh and topo 6,345, sweep 3,076, editor-core 3,541, all pass.
- Slow rows: sweep containment, cavity and parity selection, 248 of 250 pass, 1 still running, 1 red (`a_rim_near_a_node…`, filed as main-red). topo selection cut off at 30 minutes, more than 1,300 of 1,668 done, 1 red (`every_withdrawn_tolerance…`, your known red; I did not run it on the merge base).
- Gates: `system-libm-calls` red (known); `view-cache-agrees` and `viewer-rosters` hit my 100 s limit, so unread.
- **Not run:** the demo tour (release build unfinished after about an hour); spline tools in drives beyond poses that refuse on both trees.

## Probe worth keeping (sweep test; red now, 8 lost)
```rust
let iv = |x: f64| Interval::from_bounds(x, x);
let v = |x: f64, y: f64, b: f64| (Point2::new(iv(x), iv(y)), iv(b));
let spool = revolved_about_y_at(vec![v(0.5,0.0,0.0), v(2.0,0.0,0.3), v(2.0,1.0,0.0), v(0.5,1.0,0.0)], Revolution::Full, tol);
for (x, y, wy) in [(-0.16,0.4,1e-6), (-0.12,0.58,1e-3), (-0.1,0.5,1e-3), (-0.2,0.3,0.0)] { for w in [1e-3, 0.01, 0.03, 0.05] {
    let q = Point3::new(Interval::from_bounds(x-w, x+w), Interval::from_bounds(y-wy, y+wy), Interval::from_bounds(-1e-3, 1e-3));
    let (every, near) = point_in_solid_both_ways(&spool, &[q], band, tol).pop().unwrap();
    assert!(every.is_err() || near.is_ok(), "{x} {w}: {every:?} {near:?}"); } }
```
