# Review 2 of PR 9629 (`embed/share-nothing-parts` @ f05ff0a342): NOT-MERGEABLE-AS-IS

One MAJOR, demonstrated, with a small reach: at `f64` a face on its loop's complement can be read as the bounded side, so its window misses the face. Everything else held: the slack bound, the Interval lane, every cylinder face I built, every crossing. Probes and this report: `embed/share-nothing-review2-03b41e` @ ab56a2b0d2 (head + probes + a runtime mutant switch `REVIEW2_MUTANT`; report at `probes/share-nothing-review2/REPORT.md`).

## MAJOR

**M1. At `f64` a complement face is read as bounded, and its window is the sliver it is the complement of.** DEMONSTRATED. Class: code.
- **Probe:** `clearance::review2_window_probe::review2_thin_margins_f64`. Walls from `cyl_wall_sheet_tilted`: radius 0.7 and 50, spans 1e-10 to 1e-5 rad, heights 1e-9 to 1e-3 m, at v = 0, 1, 10, 100, 990 m up the axis, tilts 0, 1e-3, ±0.3, ±2, each built bounded and with its sense bit flipped (the PR's own complement encoding). 11,648 of 20,080 build. The side is read from a ruling's direction in space, the chart normal and the sense.
- **Measured:** of 5,824 complement walls, 60 get a window under a turn. Example: r 50, u (3.0, 3.00000003), v (100, 100.0000001), tilt 0.3 reads window u (2.999999999999999, 3.0000000300000007); the face is the rest of the turn. All 60 are at v = 100 or 990; none at 0, 1 or 10.
- **Interval:** 0 wrong of 5,616.
- **Main's rule** (mutant `straight`, same scan): 5 wrong, all with straight rims. The class is on main; this head adds the 55 with curved rims, which main kept whole.
- **Cause, checked:** the shoelace is taken about the chart's origin (`cover.rs:1986-1989`), so its products are |u|·|v| large beside a loop area of 1e-14. Mutant `centred` (each corner less the first) reads 0 wrong, and decides every case: Interval then windows 5,616 bounded walls where the head windows 2,565.
- **Reach:** only the complement direction is unsound, and no at-rest cylinder face is its closed loop's complement (that region is unbounded along the axis). So this needs a complement-encoded face, as `cyl_wall_sheet`'s wall and the PR's complement row are, with its short side 1e-8 to 1e-6 m (1 to 100 bands) and its long side up to 0.5 mm, 100 m or more along the axis from the frame's origin. I did not run a verdict on one; the window alone is the demonstration.
- **What it contradicts:** `cover.rs:1941-1944` ("each leaves the window the whole tube, sheet or turn, which only costs cells") and the PR body ("rounding can only make it undecided").
- By inspection only: main's straight rule has the same exposure for a one-loop complement face on a torus or sphere, which compactness does not rule out. Whether any door mints such a face I did not check, and I did not build one.

## MINOR

**m1. The scope claim is empty: no curved harmonic image is minted off a cylinder or cone.** Doc or claim only. BY-INSPECTION plus a run.
- `chart_image`'s sphere and torus/spindle arms mint only `Angle`/`fixed_angle` pairs (`pcurve_cache.rs:13930`, 14089, 14198, 14272); the one curved `Free` channel is the cylinder's ellipse (13449-13455) and the cone's, and the cone has no channels.
- Mutant `census` (panic on a curved harmonic image on a non-cylinder face) over both fast sets, 8,477 tests: never fired.
- So "torus, sphere and sheet faces are now decided too" moves nothing, and claims 3 and 4 could not be exercised on those charts.

**m2. The new window rows do not pin the sense reading both ways.** Test gap. DEMONSTRATED (surviving mutants).
- Every bounded fixture has `same_sense` true and every complement false (618 of 618 each, read in my grid off the same builder).
- Mutant `alongtrust` (a face along its chart normal is taken as bounded): both `cylinder_window_rows` rows pass. Only the slow-set `depth_rows::walls_read_through_a_motion_are_parted_as_built_in_place` goes red.
- Mutant `againstnone` (a face against its chart normal never gets a window): every row passes, the three sweep rows included. The `0 − twice` arm yielding a window is unpinned.
- With `REVIEW2_NOREVERT=1` my grid builds the sense-against twins: all clean on the head.

**m3. Nothing at the door pins the slack, the box or the piece count.** Test gap. DEMONSTRATED.
- `noslack`, `alongonly`, `endsbox` (the piece's ends' box for `chart_box`), `pieces2` (16 → 2): every row passes, mine too. The author disclosed `noslack`.
- `halfslack`: the author's bound row passes; it goes red only at ×0.25, though its doc says "Red if the bound drops a factor" (`cover.rs:3168-3169`). My fuzz goes red at ×0.5 (worst ratio 0.529).
- A row that would catch `noslack`, not built: a sliver between two near-coincident ellipse arcs, one split into two edges so the two chord polygons do not line up, on the complement. Its polygon's sign is then the wrong one. I count the gap adjacent, not the row's subject: the slack guards only the complement direction.

**m4. The Interval brick row sits at the 0.25 s bar.** Alone in the gate env, three runs: 0.227, 0.297, 0.302 s. The author reports 0.22 s. Code.

**m5. The PR body's "why at the window layer" list is stale.** "The rule reads no arithmetic, so it has no rounding to be wrong by" describes the withdrawn presumption; the next bullet describes the shoelace. Doc or claim only.

## NOTE

- At `f64` a piece's slack can round to 0: 1 of 20,000 far short pieces (area 3.7e-27; `review2_a_far_short_pieces_slack_at_f64` is red on the head for that one piece). Harmless beside M1.
- `Channel::Along` rates are read by `curved_piece_slack` with no check; `ChartChannels::of` keeps planes out of both callers, so it is unreached.
- The new row `the-part-ask-reads-a-plane-against-a-spindle-sheet…` is a latent refusal, not latent unsoundness; P3 is defensible, P4 arguable.

## The claims

1. **Slack bound: held.** Checked line by line: `chart_box` and `eval` read the same lifted image; the rate bound is right for `Angle` (linear) and `Free`; either axis is a valid x; the factor of 2 is applied once, at the decision. Fuzz `review2_a_pieces_area_is_within_its_slack_over_random_pieces`: 41,000 pieces in nine families (large linear term, near-degenerate ellipse, over a turn, self-crossing, backwards), worst area/slack 0.529.
2. **Interval: held** (`structure_positive` is `lo > 0`; 0 wrong sides). **`f64`: falsified**, M1.
3. **No face cut short: held on the cylinder.** 307 walls at `f64` and 311 at Interval (six frames, one about `y`, one r 50 far out, one r 1e-3; spans crossing the seam, 1e-5 rad, and a turn less 1e-4; tilts to ±30) lie inside their windows, 2,651 points each; 304 take their span. Every complement takes the whole turn. Torus, sphere, sheet: could not build, m1.
4. **No crossing Embedded: held.** `review2_a_brick_anywhere_on_the_fillet_cylinder_is_never_embedded`: 2,304 bricks (half-widths 5e-5 and 2e-6) on and just inside every edge of the boolean-built `9v1`, the face's region read from its edges' carriers by crossing parity, both fillet orders, as built and turned 1.1 about (1,2,3): 2,302 Crosses, 2 other, 0 Embedded. `f64` only, and not mutant-validated (385 s a run). The crossing-walls row passes on the head, three runs.
5. **Fixtures: held, with a caveat.** My reading in space agrees with the author's winding on every case. The winding reads the door's own inputs (`face_window_steps`, `eval`) and its convention, so it is independent of the arithmetic, not of the lift. In the complement row `assert!(!c.bounded)` follows from the flipped bit and cannot fail on its own.
6. **Mutants**, rows that go red:
   - `trust`: the complement row, the crossing-walls row. `straight`: the holds row, the re-baselined sweep row. `nosense`: the complement row.
   - `cuthi`, `cutlo` (window 1e-6 rad short at either end): the holds row.
   - `quarterslack`: the bound row. `halfslack`: none of the author's.
   - `noslack`, `alongonly`, `endsbox`, `pieces2`, `againstnone`: none. `alongtrust`: the slow-set row only.
7. **Readers.** `bounded_side_loops`: `cover.rs:2196` and `cover.rs:2157` (only where not `across_u`). `bounded_chart_window`: `cover.rs:457` (the torus face cover) and `clearance.rs:5566` (`window_of`). `chart_boundary`: `boolean/mod.rs:9516` (`chart_first_exit`; row `U` is `across_u`, row `V` is torus and sphere) and a test at 11888. `window_of`: `clearance.rs:746` (`Side::windows_at`, so `embedded`, `min_separation`, the measure lane) and the test `asks_of` at 377. By m1 only `window_of`'s cylinder arm changes; the boolean's first exit and the torus cover read what main read. A narrower superset is sound for each.
8. **Fast sets: held.** Head: topo 5418/5420 (the two `side_reader::boxed_brick_rows::tilted_cap_rows` reds), sweep 3057/3057. Base 90e3bf07e6: topo 5415/5417 with the same two reds, sweep 3055/3055. No name differs but the five rows the PR adds. Whole-set wall time: topo 30.2 s against 29.6 s, sweep 63.7 s against 65.3 s. New rows alone: holds 0.12-0.15 s, complement 0.11 s, bound 0.012 s, brick 0.09 s, Interval brick as m4; the re-baselined row 0.93-0.95 s (slow set). No separate five-body spot check: the census run stands in for it.
9. **Filings: held.** Each row says what was measured. `work.py lint` passes.

## Style

Exercised: Q1 (both greps, and a sweep for other readings of the same quantity), Q3, Q4 (a prose sweep for the straight-images premise: none left), Q5, Q7. Not exercised: Q2's blame of comment against code, Q6's register check, Q8 (I did not read `cover.rs` whole).

- `geom-brep/src/props/curved.rs:141-157`, `props/quad/rotational.rs:2108-2116`, `topo/src/validate.rs:1606-1613`, `cover.rs:1945`. The kernel already reads "the sign of a cylinder face's signed chart area against its sense" (`boundary_material_sign_loops`, the rotational lane's Green form, which tier 3 holds the sense bit to), enclosed and refined over pieces. `bounded_side_loops` is a second reading of that quantity with its own pieces, slack and decision. Two implementations of one logic is the P1 class in `work/README.md`. `likely`
- `cover.rs:1986-1989`. The shoelace about the chart origin is what M1 rests on; it also leaves Interval undecided on half the thin walls it could decide. `sure`
- `cover.rs:2176-2178`. `PIECES`' doc names only `chart_boundary`; `bounded_side_loops` now reads it for a different purpose, and nothing says 16 is enough or needed (`pieces2` moves no row). `sure`
- `cover.rs:1969-1973` and `2126-2130`. The same `cut` closure, written twice. `sure`
- `cover.rs:1958-1966`. A `match` on `harmonic_rates()` whose first arm's guard reads two other accessors and whose last arm returns. It took me three reads. `likely`
- `cover.rs:1967-1980`. `slack` is accumulated as a side effect inside the arm that builds `at`. `unsure`
- `cover.rs:2010-2021`. `b` is the box and `bb` the sine vector, and the closure `rate` rebinds `a, b, l`. `sure`
- `cover.rs:1999-2009`. The slack's doc is a proof I could check against the code. It leaves the last step (half the width, twice the piece's variation, so `w·Var`) to the reader, and does not say the box's convexity is what holds the chord. `likely`
- `cover.rs:1399`. One doc line runs to 120 columns. `sure`
- `cylinder_window_rows.rs:50-178`. A 130-line macro where a generic function would do. `likely`
- `cylinder_window_rows.rs:11`. A third `const TURN` beside `injective::TURN`. `sure`
- `cylinder_window_rows.rs:15-18`. `bottom` re-derives the fixture's plane by hand; nothing ties it to `cyl_wall_sheet_tilted`. `likely`
- `cylinder_window_rows.rs:83-89`. Build against the normal, then revert: why that gives the patch's side is asserted, and it is also why every bounded face has one sense (m2). `likely`
- `band_turn_overrun_fillet_model.rs:561-564`. `named` finds a face by a substring of its key's `Debug` text. `likely`
- `band_turn_overrun_fillet_model.rs:652`. The face's side of the ruling is read from "z rises", as built only; the comment says so. `sure`
- One rule per chart: yes, `bounded_side_loops` has no carrier match. `sure`

## Spec deviations

- Reported by the author: `noslack` survives the window rows; the cone and the hollows are not covered.
- Not reported: M1; m1 (the scope moves nothing off the cylinder); m2; `pieces2` and `endsbox` surviving.

## Rubric

- Idiom and structure: 3. One rule with no carrier case, but a second home for a reading `props` already has.
- Test quality: 3. The rows go red on `trust`, `straight` and a 1e-6 cut; five mutants survive them.
- Doc and comment honesty: 3. The slack proof checks; "only costs cells" and the scope claim do not hold as written.

## Executed and read

- **Executed** (gate `test` env, one target dir): the author's 3 topo rows and 3 sweep rows alone, 3 runs each; the crossing-walls row; my 9 probe rows; 16 mutants; topo's and sweep's fast sets at the head and at the base, and the head's under `census`; `work.py lint`.
- **Read only:** `cylinder_window_rows.rs` and the slack rows in full; `cover.rs` 425-470, 1330-1620, 1850-2260; `window_of`; `chart_first_exit`; `pcurve_cache.rs`'s channel, box and mint arms; the PR body, the unit's row and the four edited rows.
- **Not read:** the rest of `cover.rs` and `clearance.rs`, the sweep test outside its diff, the first review, hosted CI.
- The head's sweep fast set and the census ran on the probe build with the switch unset; topo's head run and both base runs are clean checkouts.
- **Wall clock:** 1 h 45 min, about 70 min of it builds.
