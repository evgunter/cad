HEAD ON ANY CARRIER REVIEW — APPROVE-WITH-FIXES: no head ran past the level on any body tier 3 accepts, but a head leaving a closed spline's seam vertex toward one side stops at the vertex, 0 to 1.8 ε off the face

PR 9999 at 97333fa7298b30f5006138b1e7b91e1bc576f904. Probes: `(probe branch)`.

## Verdict
**APPROVE-WITH-FIXES.** The distance bound and the path argument hold, with one unstated premise (F2). Fix F1 before the rest ask is wired. F2 to F5 are a premise and texts to correct.

By the letter of the brief F2 is a MAJOR: a head is decided well past the level. I grade it MINOR because tier 3 refuses the only kind of body I could show it on. That call is yours to overrule.

## MAJOR
None on a body that tier 3 accepts.

## MINOR

**F1. A head from a closed spline's seam vertex is not read toward the domain's high end.** DEMONSTRATED. Class: code, test gap, claim.
- Where: `part_distance.rs:1400` and `1436-1438`.
- Body: `square_tube`, the face `u ∈ [0.9, 1.1]` that `path_rows` already uses. Edges leave its vertex on the seam, (1, 0, 0.2), at 45° over the interior:

| Toward | Sine | Head | Leave | Off the face at the stop |
|---|---|---|---|---|
| +y | 1e-4, 1e-2, 0.1 | at the leave | 1.1e-4, 1.1e-6, 1.1e-7 | 11 ε |
| −y | 1e-4 | 1.79e-8 | 1.1e-4 | 0.00 ε |
| −y | 1e-2 | 1.79e-8 | 1.1e-6 | 0.18 ε |
| −y | 0.1 | 1.79e-8 | 1.1e-7 | 1.79 ε |

- Cause: `project_seed` keeps the first minimum, so a point just before the seam is seeded at `u = 0`, and `settle` clamps it there. The comment says such a search "goes on from its other side". But `across` drops the twin unless it is already within the level of the point, so the search never goes on.
- Checked: with that filter off (runtime mutant `twin_far`), all three −y heads reach their leave and nothing else I ran got worse. `off` is certified at whatever place is taken, so the filter guards no soundness.
- The same stop shows for a start in the middle of a side at y = −0.051. Corners at `u = 0.95` and `0.05` are fine.
- Direction is safe. Once wired, a valid body with an edge leaving a closed spline wall's seam vertex on that side would be refused. The PR body says heads that "cross a closed spline's seam, are read the same way". The seam row crosses toward +y only, starting at y = −0.37, so it cannot see this.

**F2. `path_on_face` takes a path through a cone's apex onto the other nappe where the apex is no vertex of the face.** DEMONSTRATED on `cone_cap(0.5, 1.0)`. Class: contract, doc, test gap.
- A line down a ruling from slant 0.5, through the apex: the head is 0.9, all that was asked, and it ends 0.4 from the apex on the mirror nappe. The parent's reading, ported, stops at 0.225. From slant 0.1 the parent stops at 0.074 of 0.5 and the new head takes all of it. The same at sines 1e-9 and 1e-8.
- `cell_region.rs:1191` says every frontier point of the face's chart region maps to a point of the trim. The line `v = 0` maps to the apex, which is no stop there.
- What saves a finished body is tier 3's "a pole or an apex in a face is a vertex of it" (`ChartSingularityNotAVertex`, which this fixture does raise). With the vertex there I found no way through: the path meets the stop exactly. The argument should name that premise. No row on this head reads a head on such a cap; the cap rows read the old set reading, which did guard this.

**F3. `placement_band`'s argument for a cone rests on something no longer true.** BY-INSPECTION. Class: doc.
- `cell_region.rs:309`: "a cone, whose apex both callers clear at `band` first". `path_on_face` → `side_of_station` → `witness` is a third caller, and clears the apex only past the trim's error. The closed row on the cone's apex says the point door needs "an argument for a station within the band of the apex". I found none in the diff.
- I found no wrong answer: about 600 random heads on five cone shapes, and 108 from cone corners, all within the level.
- The door's debug panic near an apex (`on_surface.rs:968`, filed P2 as `a-cone-rulings-direction-is-rounding-near-the-apex`) fired once in my port of the PARENT's reading, never in the new one. The new reading asks the same door near the apex.

**F4. A spindle sheet's heads also stop inside the band, and neither the PR body nor the row says so.** DEMONSTRATED. Class: claim.
- On two spindle patches at sine 0.5, some corners stop 6.96 ε off, the same number as the spline corner. Over random directions 3 of 40 (lemon) and 2 of 40 (apple) stop inside 10 ε, from sine 0.14 up. The parent stopped 36 and 29 of 40 there.
- Likely cause, not isolated: `placed_at_the_band` names the spindle, so its stations are placed at the band. That is filed for placement, not as a short head.
- The body names only "a steep edge from a spline face's corner". On splines it is not only steep edges: near a side, heads stopped inside the band at sines 0.02, 0.08 and 0.10. What counts is the rise against the distance from the side.

**F5. "What ships now is the station of a spline face placed by its chart point" does not hold: no shipped path reaches it.** Class: claim (yours and the PR body's).
- `side_of_station`'s only shipped caller is `by_feet`. It needs `signed_forms` and `one_disc_radius`, both `None` on a spline. `cell_region` still calls `witness`, in space.
- A panic planted in that branch did not fire in 193 rows of clearance, near run, cell region, rest and spline region. That run hit my time limit, so it is partial; the reading of the code is what I rest on.

## Claims
1. **Held.** Derived: `D − lerp = E`, `|E| ≤ 2λ(1−λ)Δt·sup|D′−k| ≤ ½Δt·sup|D′−k|`, for one constant `k` inside both midpoint enclosures. `rect_jet` hulls every knot cell. A one-place range reads one side of a crease, but its step is zero. No counterexample.
2. **Held for soundness.** For length it fails at F1.
3. **Held, given F2's premise.** On a spline the image and the space curve differ by at most ε, a fit's allowance included, and the stops are cleared at 10 ε. Collapsed side, hole, slit: by inspection. `Region::Whole` answers yes with no check, rightly. I could not build a frontier the kernel takes for a seam: an edge states one image per chart.
4. **Held.** The bow bounds the path from its chord at the same fraction. The hull form is a box holding both ends, so a distance from below holds.
5. **Held.** The door decides at the verdict's band (ε to 10 ε) for every spline face, and about the point's own sheet. No shipped answer moves (F5).
6. **Held.** The lead shares its end exactly, is cleared by its own bow, and stays in the domain. Leads are read on splines only.
7. **Sound; short at F1.** A piece across a seam is cut until its middle reads it.
8. **Held.**
9. **Held in what I ran.** 1200 random heads on ten analytic patches in two poses, against the parent's reading: none shorter, 33 longer. From corners none was inside the band; the parent had 2 on a flat cone. `f64` only.
10. **Spline corner filed on PR 9992, still open. The spindle is F4.** Motion and the collapsed side: read only.
11. **Held.** No other reader found. `near_region_lifted` survives for tests only.
12. **Mostly held**, below.
13. **Held.** Four sides 15 to 21 ms, 82 sides 46 to 77 ms, all at 78 cuts. The dearest random heads took 0.1 to 0.8 s, on a loaded box.
14. **Not wholly**: F1, F3, F4, F5.

## Mutants
One build, switched at run time, over the unit's 16 rows.
- **Red, the author's**: bow dropped, deviation at the middle, station in space, trim not cleared, no lead, no seam.
- **Red, mine**: bow halved, lesser end, no turning at all, the path's turning left out, lead not cleared, undecided read as inside, level at 12 ε.
- **Green**:
  - *Rate read at the two ends alone.* Soundness rests on it and no row holds it. The bounds row wants a path whose ends agree and whose middle does not.
  - *First or last arc dropped from the path's stops; vertices dropped.* The shared step has its own rows for this. No row holds that the path is given every stop.
  - *Twin taken without its distance.* It guards nothing, and see F1.

## NOTE
- The PR body says no spindle face row could be had. The rows' own `Patch` builds one with a one-line change (`Kind::Torus` with R < r as a `Spindle`): `rv_a_spindle_sheet` on my branch.
- The only hosted check on this head is `merge ref`. The test counts in the body are local and I did not re-run them.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `part_distance.rs` and `cell_region.rs`.
- **[matters most] Q4, sure.** `cell_region.rs:309`, "both callers" (F3). The class is a premise that counts its callers. `spline_region.rs:151` is another: "Reached on a boolean operand's spline face: a finished body", now also reached from the clearance engine.
- **[matters most] Q5, sure.** `part_distance.rs:1436`: the comment promises what the code does not do (F1).
- **Q1, likely.** The mean-value bound is written three times: `farthest_from_edge`, `path_beside`, `FacePath::between`. Two point at the first for the argument, and each spells `½·turns` itself.
- **Q1, likely.** `foot_station` and `chart_place` both turn a point into a chart place. They differ in band, lift and how they treat a pole, and neither names the other.
- **Q7, likely.** `near_region_lifted` is now test support for a composition nothing ships, so the rows on it hold a door with no caller.
- **Q7, unsure.** Each spline station builds the whole trim and its Bézier cells again, and a failing path may ask up to 18.
- **Q7, unsure.** `turns` is a public field read by `part_distance`, so the bound lives in two files.
- **Q3, likely.** `path_rows`' seam row goes one way through the seam, the way that works.
- **Q2, unsure.** `NearPiece::chord`'s factor is defended by a measurement (1.01 to 10, a hundred, a million) that nothing takes again. It moved here from `plane_feet`.
- **Q7, sure, small.** Unwrapped doc lines at `cell_region.rs:781` and `part_distance.rs:1886`.

## Spec deviations
- Reported: no face row for a spindle or a collapsed spline; short heads at a spline's corner.
- Not reported: F1, F4, and the premise in F2.

## Rubric
- **Idiom and structure: 4.** One reading for all carriers, and five copies of the region door folded into `answer`.
- **Test quality: 3.** Closed-form leaves and 13 of 18 mutants red, but the seam is read one way only.
- **Doc and comment honesty: 3.** The arguments are careful. Three sentences are false on this head (F1, F3, F5).

## Executed, against read
- **Executed**, at opt level 1, ε 1e-9, `f64` bodies: 1200 analytic heads against the ported parent, 348 from analytic and spindle corners, 300 from spline corners, 120 on two spline faces, the apex cap, the seam vertex, cost, and 18 mutants.
- **Only read**: `Interval` bodies, other tolerances, a collapsed side in a face, holes, the sweep crate, the wired rest ask.
- **Wall clock**: about 40 minutes, most of it three builds.

(Correction, sent 09:38:36Z: claim 9 is 30 of 1200 heads longer than the parent's, not 33; F3's cone evidence is 720 random heads on six shapes and 148 from corners. No finding or grade changes.)
