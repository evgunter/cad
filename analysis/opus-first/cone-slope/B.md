# Review of PR 10890 at `fa3cb5ad84`

**Verdict: NOT-MERGEABLE-AS-IS.** One reader still takes the sine and cosine of the slope as if it were an angle, and a certified read answers wrongly because of it. The fix is one line. Everything else is MINOR or below.

Started 05:25 UTC, ended 07:23 UTC.

## Findings

**1. MAJOR (sure; code; DEMONSTRATED).** `crates/geom-brep/src/pcurve_cache/line_incidence.rs:182` takes the slope for an angle.

`Axial::cone(slope: f64, …)` does `geom_core::Real::sin_cos(slope)`. Its caller at `:115` passes `middle(slope.get())`. On main the parameter was the half-angle, so the rename compiled and the meaning changed.

This function places the interior parameter where a line's distance from a cone peaks. So `read_incidence`, `read_edge_incidence` and `read_edge_incidence_held` no longer read the supremum that their docs promise ("`Zero` shows the carrier within the band").

I drew chords between two points of a cone, all standing at least 20 ε off it inside, at ε = 1e-9. The table counts those read as lying **on** the cone:

| slope | head, `f64` and `Interval` alike | main | worst chord read "on" |
|---|---|---|---|
| 0.05 | 923 of 2462 | 0 | 8.6 µm off |
| 0.546 | 2257 of 2850 | 0 | 1.4 cm off |
| 1 | 2675 of 2931 | 0 | 7.7 cm off |
| 1.5 | 2706 of 2906 | 0 | 9.0 cm off |
| 3 | 2561 of 2757 | 0 | 5.2 cm off |
| 20 | 2270 of 2495 | 0 | 6.8 mm off |

- For a chord 5.2 cm off the slope-3 cone, `read_edge_incidence_held` mints `Recorded { value: 2.1e-16, by: Band }`. Main refuses it with margin 5.23e-2.
- **Reach:** I found no end-to-end wrong body. `chart_pcurve` still refused, or escalated on, all six chords I tried. The edge certificate (`certify.rs:6524`) takes this read before its nine-point residual samples, so the samples are what is left to catch a line there.
- **Why the author's rows miss it:** `line_incidence_rows.rs` draws cones only at half-angles 0.5 and 0.05, where `k ≈ α`, and seldom draws a chord.
- With `Real::slope_sin_cos` on that line, both of my rows go green.
- **Class:** a bare `f64` or `T` crossing out of `ConeSlope`. I listed every other `slope.get()` use in `crates/*/src`, `demos` and `tools`, and found no second instance.

Rows are pushed on `<own rows branch>` (`ca64a51da3`): a wide cone in the existing search, and a chord across a cone at five slopes. Both are red at the head. That branch also raises the count in `a_line_on_the_chart_…_is_not_read_off` for the third cone, and that row passes.

**2. MINOR (sure; claim 12; DEMONSTRATED).** `crates/step-export/tests/export.rs:729`: the re-read ellipse pin is farther from the truth than main's.

This is from a 50-digit computation of the cut (slope 1, plane through `(0, 0.4, 0)`, normal `(0.3, 1, 0.2)`):

| value | main's error (ulp) | head's error (ulp) |
|---|---|---|
| semi-major | −0.65 | −2.65 |
| semi-minor | −0.64 | −0.64 |
| centre x | −2.5 | −6.5 |
| centre y | 1.7 | 2.7 |
| centre z | −0.15 | −4.1 |

These are still roundings. But the pin moved the wrong way, and nothing says so.

**3. MINOR (sure; docs and contract; DEMONSTRATED).** `crates/sweep/src/revolve/mod.rs:693-703`, and the same claim in the PR body ("takes a run of about `1e154` m to reach").

`WallSlope`'s doc says a wall gets there at a slope "under about 10¹⁵⁴". That assumes a rise of 1 m, but the rise only has to clear the band. Refused as `Flat`:
- run 1e149, rise 1e-6, slope 1e155 (ε = 1e-9)
- run 1e145, rise 2.7e-11, slope 3.65e155 (ε = 1.37e-12)
- run 1e149, rise 1.37e-9, slope 7.3e157 (ε = 1.37e-12)

**4. MINOR (sure; code; DEMONSTRATED).** `crates/geom-core/src/dual.rs`, `slope_sin_cos`: the sine's derivative at `Dual` loses its digits on a flat cone.

It is the quotient rule on `k/√(1+k²)`, which cancels as `1 − k²/(1+k²)`:

| k | sine's derivative reads | exact |
|---|---|---|
| 1e5 | 9.999989e-16 | 1.0000e-15 |
| 1e7 | 1.006e-21 | 1.0e-21 |
| 1e8 and up | 0 | 1e-24 and down |

Main's chain through the angle held about 8 digits at 1e9. At `Dual<Interval>` the enclosure holds the truth but straddles zero from k = 1e8. The absolute error is about `u·cos α`, so its effect is small. The row tests k = 0.2, 1 and 7.5 only, to an absolute 1e-15. The cosine's derivative is good up to about 1e70 and reads −0 from about 1e78.

**5. MINOR (sure; docs; BY-INSPECTION).** `crates/geom-brep/tests/flat_cone_harmonic_images.rs:195` says the envelope stays within `28·u`; the constant below it is `26.0`. Commit `42483688e9` put the ceiling back and left the sentence. So the brief's "26 to 28" is not true of this head: no ceiling was raised there.

**6. MINOR (sure; docs; BY-INSPECTION).** `crates/geom-brep/src/intersect.rs:3363-3367` (`pair_bound`, step 5) justifies a rounding charge by a premise that no longer holds: "the sine and the cosine are quotients by one root, whose rounding drops out of theirs". Since `42483688e9` the two are rounded separately off a double-double. The plain fallback is `k/√s` and `√(1/s)`, which share no rounded root either. The `6u` itself looks no worse than on main, but its stated reason is false.

**7. MINOR (likely; test gap; DEMONSTRATED in part).** The tied starts in `coincidence` (`crates/topo/src/clearance.rs:4822`) have no row that names them. With only the first tied start tried (`.take(1)`), `cargo test -p topo --lib clearance` stays green, 261 of 261. I did not run the editor-core and sweep suites against that mutant.

**8. NOTE (sure; docs; BY-INSPECTION).** `crates/topo/src/clearance.rs:3084`: `on_face_stations` still says each side "gains one station more" from "the lattice's closest pair". It can now gain one for every tied pair, up to 81.

**9. NOTE (sure; code; DEMONSTRATED).** Readers do underflow below the ceiling. `ConeSlope::cosine_squares_less` and `cosine_less` answer exactly 0 for slopes 1e90 against 2e90. By inspection, `conic_cone_form` forms `k²·(q·â)²`, which leaves the finite range near the ceiling. No profile gets there past the session box.

**10. NOTE (sure; docs; DEMONSTRATED).** `cone_slope.rs:32-34` says every slope held has a positive cosine "at every scalar". The mint holds `[1, 2^600]` at `Interval`, whose cosine reads `[0, 0.707]` and whose sine reads up to 2.9e180. Past 2^±500 the enclosure is also wider than "the slope makes it" (`real.rs`, the trait doc).

**11. NOTE (sure; contract; DEMONSTRATED).** `from_half_angle` refuses enclosures that the old mint held: `[1, 2]`, `[−1, 4]`. The type's doc says so; the PR body does not. `[−2, 0.25]` is refused as "not below a quarter turn", which names the wrong end.

**12. NOTE (sure; DEMONSTRATED).** STEP angles creep.
- Over 400,000 random angles, one trip moves none by more than one ulp.
- On the second trip, 230 move again.
- After 50 trips the worst is 32 ulps off.
- The body's "a second trip moved none" is true of its own sample only.
- A slope of 1.6e16 or more exports as the `f64` π/2, which import refuses. I know of no body that gets there.

**13. NOTE (likely; test code; BY-INSPECTION).** `cone_pair_search.rs:886` asks whether two apertures are equal by a tangent of an arctangent. For frames built through `slope.half_angle()` (`:971`, `:996`) that can miss equality, and the pose then reads as degenerate and may be skipped.

**14. NOTE (sure; pre-existing).** `Interval::cone_foot` at the apex itself answers an empty enclosure (0/0) for the standing, where `f64` answers 0. By reading, main's form divides 0 by 0 there too.

## The thirteen claims

1. **Held where checked, but broken by finding 1.** 600 random frustums, cones and partial revolves, each also turned rigidly, at the three ε, against a build of the merge base: no verdict class differs. Largest volume error at 1e-9 is 2.2e-14 (main 4.4e-11); at 1.37e-12 it is 1.6e-11 (main 4.4e-8). Booleans were barely compared, see below.
2. **Broken:** finding 1.
3. **Held** in shipped producers, by reading. `lean.rs:410` still forms the slope as `sin/cos`.
4. **Held for the points refused:** ten values agree at `f64`, `Interval`, `Dual` and `Sym`. **Broken** for "no reader underflows" (finding 9) and for the enclosures no longer held (finding 11).
5. **Held for the bounds:** 61,790 slopes against exact integers, including 40 ulps either side of the range's edges. `f64` is always within an ulp, no enclosure misses, and a stated point is at most 2 ulps wide. 40,000 random boxes: none misses, and inclusion holds. **The derivative is weak** on flat cones (finding 4).
6. **Held in effect.** The ceiling is 26 (finding 5), and `running_cos`'s `3u` is right by derivation.
7. **Held:** the sine and the angles' difference agree to their digits on needles and flat cones. `sin x < x`, so only differences near a radian read differently.
8. **Held at `f64`:** apex, axis, both nappes, and slopes up to the ceiling. See note 14 for `Interval`.
9. **Held as measured,** with note 12. The corpus was not run.
10. **Held by reading** that they decide nothing. Cost was not measured. Test gap: finding 7.
11. **Held.** The Python tag has one home, neither tag is in the stubs or docs, and I found no stored document that holds a cone's opening.
12. **Broken:** finding 2. The cone-face readings do hold: I re-ran the 60-digit oracle and all 66 pinned references match it exactly. The lantern's neck is back at main's value on this head.
13. **Partly checked:** finding 7. The other new rows' mutants were not run.

## Deviations from the row

- "`k > 0` and `1/k > 0`" became a ceiling of `2^511`. Disclosed, and reasonable.
- `a_turned_spindle_body_stays_finished` now skips turned images below ε = 3e-12. It has a tracker row but is not in the PR body.
- **Silent:** finding 1, where "every `half_angle` reader moves" was missed once; and finding 2.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. Those that matter most are marked ★.

- ★ **A slope leaves its type as a bare number** (sure). `Axial::cone(slope: f64)`, `cone_foot(…, slope)`, `Cover::frustum(…, slope: T)`, `BandRecord::Frustum { slope: T }`. Most readers were changed to take `ConeSlope`, and the one that was not is the bug. I would look at every remaining `.get()` that is an argument.
- ★ **The cone residual has two arithmetics** (sure). `implicit.rs:131` now forms `(ρ − k·s)·cos α`. `cone_offset` at `:139` still forms `ρ·cos α − s·sin α`, and its doc calls itself "`cone_elevation`'s arithmetic". `props/curved.rs` and `boolean/fan.rs` use the second. The two can differ in the last bits where they used to agree.
- **`cos²α` has several spellings** (sure). `squares().1`, `Interval::one()/(1 + k²)` written out at `pair_section/ruling.rs:3246`, `per·(1 + k²)` in `conic_cone_form`, and `cos().powi(2)` elsewhere.
- **`slope_sin_cos` in double-double is written twice** (likely). `geom_core::exact` has it, and so does `conic_oracle/exact.rs:313`. That may be deliberate for an oracle, but nothing says so.
- **Stale prose from the rename** (sure). `pose.rs:570` ("the stored angle's computed pair"), `envelope_lemma_fuzz/projected.rs:2125` and `:2168` ("the cone's stored angle"), and findings 5, 6 and 8. This is one class: sentences that the last two code commits overtook.
- **Fixtures that hold a ratio still go through an angle** (sure). 17 lines call `fixture_half_angle(…atan…)`, for example `test_support_fixtures.rs:348`, `carrier_resolution.rs:305` and `enters.rs:1194`. The unit's own rule is that a producer states the ratio it has.
- **`running_cos` is a hand charge "owed a re-posing"** (likely), beside three more new `bare-rounding: re-pose` marks in `implicit.rs`. I saw no tracker row named for them.
- **`Estimator` keeps `Result<_, f64>` for a cone that "never declines"** (`recognize.rs`; likely). `estimate_cone` is now only `Ok(cone_pose(…))`.
- **Long or broken doc lines** (sure). Reflow was skipped in `real.rs` (`plain_cone_foot`, `slope_sin_cos`), `aperture.rs`, `lean.rs:527` and `extent.rs`.

## Ratings

- **Idiom and structure: 4.** One type and one mint, and most readers take the type. Marked down for the bare crossings, one of which is the bug.
- **Test quality: 3.** The exact-integer row for the pair and the cone-foot references are strong. But the incidence search never left the range where `k ≈ α`, the derivative row avoids flat cones, and the tied starts have no row.
- **Honesty of docs and comments: 3.** Choices are openly argued and work rows are filed. But a ceiling, a rounding argument, a station count and the `10¹⁵⁴` bound are each untrue at this head.

## What I ran and did not run

**Ran:** probes in `geom-brep` and `sweep`, on the head and on a merge-base build; the line-incidence rows with and without the fix; the cone-face oracle; one mutant.

**Did not run:**
- the full suites, the STEP corpus, the viewer and the Python build
- the author's named mutants
- boolean comparisons beyond one cone-against-brick pose per ε (all three ops refuse alike on both trees); cone pairs took over three minutes each in a debug build
- the cost of the tied starts

**Housekeeping:**
- The scratch directory I was given is shared, and held files of another session. I saw their names only and opened none.
- My first build log overwrote an existing `b1.log` there, which was not mine. Its earlier content is lost, and I removed the file when I cleaned up.
- My target directory, base worktree and probe files are deleted. `<own directory>` is back at the frozen head, with the local branch `<own rows branch>` left in it.
