# Review B of PR 10382

## 1. Verdict
**APPROVE-WITH-FIXES.** The cure is real and correct in ℝ, and the suites are green at three ε. No MAJOR. Five MINORs: one unsound corner in `Interval::axis_foot` (below 2^-100, one-line fix), a body-level cost larger than the filed row allows, one inaccurate measurement claim, one stale trait doc, and two junction-turn mutants no row catches.

## 2. Findings
**m1 MINOR. DEMONSTRATED, sure.** `Interval::axis_foot` is unsound where a box's middle is snapped to zero from outside the box. `interval.rs:940-947` takes the middle as 0.0 when |mid| < 2^-100, and `:963` hulls with it, but `:989-997` reads `n` from the output `radial`, which covers the box only. Cases with a = 2^-99:
- `at = (1, [4.0e-32, 5.5e-32], 0)`, `by = (a,0,0)`, `o = (1,0,0)`, `k = (0,0,2)`, `r = 0` returns a certified [1.57874e-30, 1.57913e-30] against a true [1.57823e-30, 1.57868e-30]: disjoint.
- `at = (1, [1.0e-31, 1.25e-31], 0)`, `k = (0,0,1)`, `r = a` panics in debug (`meet_readings`).

Of 200 such boxes, 76 panic and 51 are certified excluding the truth. The error is < 8e-31 absolute, and no session-box reading reaches it. 1,300 boxes in 13 other classes held at 37 points each. The PR's row uses symmetric boxes and corners only.

**m2 MINOR. DEMONSTRATED (measured).** The cost shows at body level. Release builds, true main vs head, least of 8 rounds of 30:

| body | `mass_properties` | `finish` |
|---|---|---|
| rod | ×1.7 | +9% |
| rod, placed | ×2.9 | +46% |
| plate, 4 holes | ×1.5 | +4% |
| plate, 4 holes, placed | ×3.9 | +21% |
| plate, 16 holes | ×2.4 | +13% |
| plate, 16 holes, placed | ×4.8 (0.49 → 2.35 ms) | +12% |

The P4 row's "only if a body shows it": one does. Not needed where the origin is near the face. Cheaper sound paths: the exact foot only where the lever |w|/ρ is large, and a radial-only door for windings and joints.

**m3 MINOR. DEMONSTRATED.** The body and row misstate the 990 m walls' junction margins (`[0, 1.09e-12]` to `[0, 1.27e-12]`, "10 to 20% narrower"). Measured:

| arcs | head | main's formula, same ends |
|---|---|---|
| 1 | 1.27e-12 | 1.42e-12 |
| 6 | **2.11e-12** | 1.05e-12 |
| 40 | 1.05e-12 | 1.07e-12 |

At 6 arcs the new read is twice as wide. Both escalate, and the pin move is genuine.

**m4 MINOR. BY-INSPECTION.** `Real::axis_foot`'s trait doc (`real.rs:884-887`) is stale, and `interval.rs:929`'s "past 2^±100 reads plain" is false at m1's corner.

**m5 MINOR. DEMONSTRATED.** No row pins `turn_over`: reversing the step (`curved.rs:2431`) and dropping `a·step` (`closure.rs:347-352`) leave the geom-brep suite green.

NOTEs:
- n1: the P2 interval-offset row is closed although its witness widths did not move.
- n2: the `ruling_on_wall_rows` rewrite is not listed in the body.
- n3: the green-conditioning restatement is a tightening.
- n4: an idealised reference misses by loop closure error levered; against the stored boundary all 3,456 hold.
- n5: f64 about a point 700 m away misses up to 3e-10·A (carry rounding, as before).

Style:
- s1: `cylinder_face_about`'s three arguments must agree by convention, and the anchor is computed twice (marked).
- s2: the test helper `carried` re-spells `quad_lane::moved_by` without vertex points (marked).
- s3: `about_axis` alias and namesake.
- s4: three near-pairs.
- s5: two `T::axis_foot` conventions.
- s6: a 400,000-origin search.
- s7: `≤ volume_pad + 1e-12` with an unbounded pad.
- s8: duplicate centre helpers.
- s9: dead `AnchorPlace` (filed).
- s10: the long doc where m1 sits.

## 3. Claims
- C1 broken in one corner (m1), held elsewhere (mean-value form re-derived by hand).
- C2 held: 4,176 readings, three axes, home and placed, radii 1e-3 to 10, origin 0 to 10 km, all intervals hold a 60-digit reference, f64 miss independent of the origin. The PR oracle holds 63.
- C3 held: a bumped rim reads below 1e-12, escalates 1.05e-12 to 9e-12, refuses from 1.2e-11.
- C4 held by reading and suites; topo green at three ε.
- C5 maths held; one measurement broken (m3).
- C6 held.
- C7 disclosed honestly, cost understated in rank (m2).
- C8 mostly held: red for each width term, hulls collapsed, `n` at the middle, levels from the origin, and more; surviving m5's two; reinstating the slide not run.
- C9 held as far as run: main's contact red and two harness rows.
- C10 mostly held (n1, m3, m4).

## 4. Rubric
Idiom 3; test quality 4; doc honesty 3.

## 5. Executed
Debug builds of four crates and suites at three ε; the foot against exact rationals; faces against two mpmath references; off-axis verdicts; the PR oracle; 990 m margins; 23 mutants in a private copy; release timings of head and main. A first timing run was void (cargo reused the PR's libraries) and was rebuilt. A stray mutant run is discarded. A failed command listed five names in /home/user, none opened. Silent: m1's corner, m4, n2.
