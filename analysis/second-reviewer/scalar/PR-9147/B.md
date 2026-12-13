# Review — PR 9147, the ring composite states its enclosure (head `4c9c76dfd`, base `3220734c9`)

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR (F1) needs either a root-slack rung or Ev's ruling before merge. The rest is fix-pass work. At `Interval` the PR does what it says.

Rows, oracle, comparison and mutant results are on `scalar/review-composite-<own rows branch>` (commit `<sha>`): `crates/geom-brep/src/curve_face/composite/own_probe_rows.rs` and `review-probes/<own>/`.

## Findings

**F1 — MAJOR, DEMONSTRATED. At `f64` the stored root stands bands from the model's root with a stated reach of zero, and the lever this PR deletes was the only thing covering that.**
- Measured with my own exact-rational oracle (`oracle.py`: `fractions`, general de Boor, residual sign as `implicit_residual` writes it). It reproduces the PR's table (cylinder 1 km, sine 1e-3: 0.0559 band).
- At the CI's ε = 1e-12 row (`ZERO_OVERRIDE=1e-12`), on the PR's own fixtures, the bracket is one scalar or two adjacent, reach 0 to 3e-17 m:
  - cylinder 1 km, sine 1e-3: exact root **55.9 zero bands** away (5.6 escalations);
  - cylinder 1 km, sine 1e-2: 5.09 bands; torus 100×0.1, sine 1e-3: 5.18 bands.
- At the default ε, inside the 1 km session box, below the PR's sines:
  - sphere 1 km, sine 1e-3: 0.0988 band (the row's bound is 0.1);
  - cylinder and sphere 1 km, sine 1e-4: 0.727 band; sine 1e-5: **5.4 bands**, reach 0.0.
- Main, same cylinder at ε = 1e-12: stored 16.3 bands from the exact root, but with reach 1.0e-9 m (1000 bands). The lever covered the displacement; the head's float step does not.
- Consequence: a trim edge within one zero of the stored point reads `OnEdge` for "every candidate" while the model's root is 5.6 escalations to one side (`In` or `Outside`). Shown by the measured distance plus `reach_rows`' own reading (on the edge with a tiny reach is `OnEdge`; two escalations in is `In`); I did not build a topo body for it.
- The PR calls this rounding that `[simple.conditioned]` forbids charging, and files a P3 wording row. The tree's own practice says otherwise:
  - conic doors carry `conic_quadric_sub_root_slack` and refuse a root the band cannot hold (`conic_quadric.rs:75-81`, `circle_sphere_rows::the_root_slack_meter_refuses_a_shallow_crossing`);
  - line × cone has a root-slack rung (`line_quadric.rs:1596`);
  - the same omission on circle × torus was a **P0** (`work/germ/circle-torus-certifies-shallow-roots-off-by-more-than-the-band.md`, PR 4357).
- So "PR 8161's shape" is not what the composite gets: the conic's bracket sits behind a slack meter, the composite's behind none.
- `enclosure_rows.rs:271-300` cannot see it: fixed `ZERO = 1e-9`, sines ≥ 1e-3, a 0.1-band allowance.

**F2 — MINOR, DEMONSTRATED. The door refuses the walk's own bracket `Unbracketed` at `Interval`; main stored these.**
- Curved rational cubic × 1 km cylinder (sine 1e-2): two of three crossings refused. Same carrier × 500 m sphere: one of three. `compare.py`: main stores all six.
- Cause (`diag_…`): the walk proves the side at the whole end `lo` (`walk.rs:703-708`), enclosure `[5.8e-14, 1.05e-12]`. The door re-reads at the outer point `lo.lo()` (`certify.rs:3023-3026, 3042-3052`) and gets `[0.0, 9.9e-13]`.
- Red row: `red_the_door_admits_the_walks_own_bracket_at_interval`.

**F3 — MINOR, DEMONSTRATED. At `f64` a bracket is not always adjacent, and `decide_each` then answers `Stretch`.**
- A crossing at parameter 1e-5 of a 1 km segment (1 cm from the start) closes on 32 floats; 1e-4 gives 4, 1e-7 gives 4096. Sixty-four halvings from `[0, 1]` cannot reach the resolution below `t ≈ 2⁻¹²`.
- False sentences: `walk.rs:113-116` ("which ends each loop first"), `walk.rs:735-736`, `walk.rs:782`, `cross.rs:732-733`, and the PR body's "at f64 one or two scalars".
- No regression: main's composite was always `Stretch`. Red row: `red_a_crossing_near_parameter_zero_closes_to_adjacent_scalars`.

**F4 — MINOR, DEMONSTRATED. At `Interval`, `decide_each` on a composite crossing is always `Each::Stretch`.**
- 220 of 220 `Interval` crossings in my dump, the PR's plane fixtures included. Only span-end meetings and exact zeros (`lo == hi`) give `Every`.
- By construction: both ends are proved on opposite sides, so they never overlap; and a halving of two enclosures never reads `Zero` in `every_scalar` (`cross.rs:694-721`).
- The PR body's "ends that overlap are read at both … halved up to four scalars" describes arms no crossing reaches. The held row is to be specified on that text. Red row: `red_at_interval_decide_each_reads_a_crossings_bracket`.

**F5 — MINOR, DEMONSTRATED (mutant green). The door's sign re-read for the composite is unpinned.** With `changes_sign("spline_composite_stored_root_bracket")` removed (`certify.rs:3070-3076`), all 490 rows stay green (geom-brep `curve_face::`, `store_rows`; topo `reach_rows`, `planar_lane_carrier_rows`, `face_reading_rows`, `end_rule_rows`, `curved_lane_spline_rows`, `offer_rows`).

**F6 — NOTE, DEMONSTRATED. Two more weak pins.**
- Knot `speed_hi` as `first.min(second)` (`walk.rs:301`): green everywhere, and my reach-against-chord check stays clean. Judged near-equivalent: at a C¹ knot the two speeds meet and the bracket is a float step.
- Reach forced to zero: one row red (`a_leaf_and_its_witness…`, an `Interval` width pin). Every `f64` row asserts only `reach &lt; 1e-6·ZERO`.

**F7 — NOTE, BY-INSPECTION.** Entered from the `Meter` arm (`walk.rs:913-915`), `past_the_end`'s continuation has no sign change, so `bracket_root` collapses onto the end and the chord test passes vacuously: `Meeting::End` whenever the end reads ON. Its doc (`walk.rs:990-997`) promises a chord bound. The displacement is the same rounding class as F1.

**F8 — NOTE.** `boxfinish/two-doors` (9104) deletes `Proposal`/`Held`/`Along::on_value_channel`. This PR adds `composite::Bracket::on_value_channel` (`walk.rs:847-859`), which is dead code once both land.

## Claims

1. **Bracket encloses the root at an enclosure scalar — held.** 480 fixtures at ε 1e-9 and 478 at 1e-12: the hull holds the exact root and both inner ends are proved, zero flagged. Covers the eleven, steep, knots (on, within and past the band), near ends, 40 float steps either side of the root, degrees 1–9, rational curved carriers, fat data (every member's root held). Widths are honest: up to 116 bands in-box at sine 1e-5. Mutants in claim order: moved a band 20 red; narrowed 19; either end's side unproved 3; ends not moved alone 1; `BISECTIONS` 20 → 28 red, 40 → 4; smaller knot speed **green**.
2. **f64 miss faithful to DL5.2 — falsified as stated (likely).** DL5.2 says the number "lies within that enclosure of the true root"; 8145's question never ruled on f64. The only trace is Designer A's aside ("trusted to the last bit of an ill-conditioned form"). The 8145 body also says these cases "read as a closed-form crossing does", and closed-form doors carry slack rungs. So this is an unratified reading with a P0 precedent against it; a P3 wording row is the wrong vehicle. The practical half is F1.
3. **Door — partly falsified.** `Bracket` is sealed (private fields, `stated`/`stated_end` and the whole `impl Proposal` block `#[cfg(test)]`). The `crosses: false` skip is sound: `inside()` then admits only the end's own parameter. `OutsideBracket` is reachable only by a moved proposal (the inside check removed: 2 red). `Unbracketed` is reachable by the walk's own proposals (F2), and the re-read is unpinned (F5).
4. **Walk keeps main's crossings — held.** `compare.py`, 1440 fixture × scalar pairs, 11 differ: 5 thin-torus `Touch` refusals now read; 2 fixtures are F2; 4 `End` → `Joined` at the same end. Against exact sign changes there is no drop and no odd extra. The `past_the_end` redirect is needed: without it 50 of my f64 fixtures and 4 topo rows refuse.
5. **DL1 at a dual — held.** Every datum lifted `Dual64::new(x, 0.37 + x)`: zero bracket differences in 480 fixtures at both ε, and the same door answers.
6. **Moved rows — held by inspection plus the green fast set (7935/7935, geom-brep and topo).** The arc/brick row has its own closed form (`bezier(mx, h, 5/6)`). Not measured: python and demos against main.
7. **Readers' API — partly falsified.** Reach ≥ the bracket's own chord on every fixture; `decide_every` is sound. The `decide_each` sentences are wrong at both scalars (F3, F4). The deleted joined-by-stretch arm answered `Joined(end)` where an end-by-chord root's reach crossed the zero and the run read ON; that is now `Reach`.
8. **Gates, prose, cost — prose falsified in places; cost held.** Stale: `walk.rs:113-116`, `certify.rs:2997-3003` (`admit_stored`'s doc omits the composite), and `piece.rs:1-4`. The sweep's blind spot omits F1's class. Cost: my dump takes 5.5–5.8 s on main and 5.1–5.4 s at the head; `composite::` rows 1.4–1.6 s on both.

**CI red:** `every_withdrawn_tolerance_stays_withdrawn` fails on the base commit locally with the identical printout. It is main's.

## Style
Exercised Q1, Q3, Q4, Q5, Q6, Q7, Q8 (`walk.rs` read end to end); Q2 by grep only.
- **Q1/Q5, sure.** `composite::Bracket` (`walk.rs:779-859`) is `half_angle::Bisected` (`half_angle.rs:728-790`) plus `crosses`, doc paragraphs included. `walk::sign_change` is a second `piece::sign_change`, and `piece.rs:1-4` calls itself the one home of that bisection. Both carry `BISECTIONS = 64`. The two already disagree on what an `Interval` end is.
- **Q3, sure.** `enclosure_rows.rs:271-281` checks the outer hull with a width bound tuned to its fixtures; the row cannot run at another ε (at `ZERO = 1e-12` it reds first on `reach &lt; 1e-6·ZERO`).
- **Q3, likely.** `end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim` accepts `In | OnEdge` while its doc says the zero stands `2K·ε` inside.
- **Q4, likely.** The fix mints the defect it closes: it retires "reach not a proved bracket" and leaves an f64 reach nothing proves. Look at the line × chart door too.
- **Q6, sure.** f64 containment is disclosed as P3 wording and owes more (F1). Python-against-main is disclosed and unscheduled.
- **Q7, unsure.** I would have the door read the bracket at the scalars the walk proved it at.

## Executed
Head build; fast set; the probe at two ε; oracle; main-against-head compare; 14 mutants on geom-brep, 3 with topo; timing; the CI row on main. Not executed: python suite, demos, the PR's rows under `CAD_TOLERANCE_EPS`, a topo body for F1, a merge with 9104 or 9127.

## Deviations
- `past_the_end` redirect (disclosed): better than the brief; see F7 for its doc.
- f64 containment not built (disclosed): owes a rung or a ruling.
- No accidental glimpse of another review branch, a late PR comment or `analysis/`.
