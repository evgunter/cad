# Review of PR 10890 (`coneslope/slope` at `fa3cb5ad84`)

## Verdict: APPROVE-WITH-FIXES

No MAJOR. For cones a user could build before, I found no verdict that moved. The fixes are all at the edges: the Dual derivative on flat cones, the slope range that only the public mint reaches (above about 1e16), a handful of unrowed helpers, and stale sentences.

## Findings

**1. MINOR: a dual's derivative of the slope's pair loses its digits on a flat cone.**
- Where: `crates/geom-core/src/dual.rs:1029` (the derivative is the chain rule of `plain_slope_sin_cos`, `real.rs:387`).
- Class code; confidence sure; DEMONSTRATED by mpmath over 4,083 slopes.
- `d sin α/dk` differences `√(1+k²)` against `k²/√(1+k²)`, so it is about `k²·u` off:

| k | worst relative error of `d sin/dk` |
|---|---|
| ≤ 1 | 2e-14 |
| 1e2 | 1e-10 |
| 1e4 | 1e-6 |
| 1e6 | 9e-3 |
| 1e7 to 1e8 | over 100% |
| ≥ 1e9 | exactly zero where the truth is `cos³α` |

- Per unit of angle the absolute error peaks near 1e-7 at `k ≈ 1e7`. The stored angle gave `cos α` to `u`.
- `d cos/dk` is fine up to `2^255`. `Dual<Interval>` stays sound.
- The unit's row (`a_slopes_sine_and_cosine_are_read_to_an_ulp.rs:115`) tries only `k ∈ {0.2, 1, 7.5}` at `1e-15` absolute. Its own docs state the closed forms (`cos³`, `−sin·cos²`) that would be exact off the posed values.

**2. MINOR: readers overflow, underflow or leave `[0, 1]` below the mint's `2^511`.**
- Class contract; confidence sure on the facts, unsure what a NaN bound does downstream; DEMONSTRATED.
- Reach: only a slope above about 1e16, which only `ConeSlope::new`/`given` can mint. Revolve is held under about 1.5e15 by the session box, and STEP by its angle.
- (a) `conic_cone_form` (`crates/geom-brep/src/implicit.rs:702-707`) forms `|⊥q|² − k²h²` before dividing by `1 + k²`. At `k = 6e153`, with a circle of radius 2 three metres from the apex, `value_at` is `−inf ± inf` and `sup()` is NaN. It overflows wherever `k²h² > f64::MAX`, so from about `1e151` at session-box heights. Formed as `cos²·wall − sin²·h²` (main's form) it is bounded.
- (b) `cosine_squares_less` and `cosine_less` (`crates/geom/src/surfaces/cone_slope.rs:407-415`) read exactly 0 once `k·l ≳ 1e81`. At `1e82` against `3e82` the truth is `8.9e-165`. `cos²α·cos²β` underflows before it meets `(l−k)(l+k)`. The enclosure stays sound.
- (c) Past `2^±500` the `Interval` pair is the plain enclosure and is not capped. `sin.hi` or `cos.hi` reads `1.0000000000000004` (422 of 4,083 sampled points). Over a box with an end past `2^500` the sine's upper end is the slope itself (`[0, 6.7e153]` gives `sin ≤ 6.7e153`). The in-range arm caps at 1 (`interval.rs:2142`).

**3. MINOR: the one way out gives an angle the one way in refuses.**
- Where: `crates/step-export/src/writer.rs:827`.
- Class code; confidence sure; DEMONSTRATED (probe output and Python `atan`).
- `slope.half_angle()` is `atan(k)`, which is exactly `FRAC_PI_2` from `k ≈ 1e16`. I read `1.5707963267948966` for 1.6e16, 1e17, 1e150 and the `f64` under `2^511`.
- A body holding such a cone exports `CONICAL_SURFACE(…, 1.5707963267948966)` with no refusal, and import refuses that number as `Right`. Same reach as finding 2.

**4. NOTE: the angle door refuses enclosures the old mint held, and the body does not say so.**
- Where: `crates/geom/src/surfaces/cone_slope.rs:289-297`.
- Class contract; confidence sure; DEMONSTRATED (table against the old predicate).
- Every `f64` point, embedded `Interval` point and constant `Dual` agrees with the old mint (22 points).
- Every enclosure that reaches `RIGHT` from inside now refuses: `[1.5, 1.6]`, `[0.5, RIGHT]`, `[below(RIGHT), RIGHT]`. The old mint held them (`lo < RIGHT`). The code's docs and a row state this.
- One that reaches below `−π/2` is told the wrong end: `[−2, 0.5]` reads "is not below a quarter turn" (the `map_err(|_| Right)` at `:297`).
- No shipped caller passes an `Interval` angle.

**5. MINOR: test gaps, by mutants.**
- Class test gap; confidence sure for the suites named; DEMONSTRATED.
- 22 mutants, switched at run time in one build. 18 die. Four survive what I ran:

| Mutant | Site | Survives |
|---|---|---|
| `sine_from` with its difference turned about | `cone_slope.rs:399` | `geom`'s rows; `geom-brep` lib `carrier_eq`/`cones`/`patch_carrier` (64 pass) |
| `running_cos` charging nothing | `cone_slope.rs:389` | `geom`'s rows; `implicit::tests`, `implicit::conic_tests`, `conic_quadric::cone_rows::{a_,the_}*` (34 pass) |
| `one_sheet_radius` without its factor 2 | `implicit.rs:324` | `implicit::tests` and `conic_tests` (23 pass) |
| `ConeOffset::shift` as `d·k` | `offset.rs:194` | `geom-brep`'s `offset_mint` (15 pass) |

- Not run: `topo` and `sweep`, which consume `shift` and the fan's `sine_from`. So these four are "unpinned where I looked".
- None of `sine_from`, `cosine_squares_less`, `cosine_less`, `squares`, `running_cos` has a row in `cone_slope.rs`. They are caught, if at all, two crates up.
- `TIED_STARTS` (`crates/topo/src/clearance.rs:4822`) has no row that names it. Commit 42483688e changed only code there.

**6. NOTE: sentences that the second commit left stale.**
- Class docs; confidence sure; BY-INSPECTION.
- `crates/geom-brep/tests/flat_cone_harmonic_images.rs:195` says `28·u`; the constant at `:206` is `26.0`, as on main. So the "26 to 28" of claim 6 is not in the tree.
- `crates/geom-brep/src/ssi/enclose.rs:619` says "a few ulps of `sin α`"; the pair is now within one.
- `crates/geom-brep/src/carrier_resolution.rs:247` says "as `libm` rounds them".
- `crates/geom-core/src/real.rs:1079-1083` gives "between the `f64`s beside its value" and "no wider than the slope makes it" with no range. Past `2^±500` a point is 8 ulps wide and a box unboundedly wider (finding 2c). It also says "monotone in `|k|`" of the sine, which is monotone in `k`.
- `crates/geom/src/surfaces.rs:178` and `docs/DESIGN.md:236` say "positive and finite"; the mint refuses finite slopes from `2^511`.
- `cone_slope.rs:28` says "every slope held has a positive cosine at every scalar"; a held enclosure such as `[1, f64::MAX]` has a cosine reaching 0.

**7. NOTE: one re-read pin moved away from the truth.**
- Where: `crates/step-export/tests/export.rs:729-730` (commit 33996d688).
- Class test; confidence sure; DEMONSTRATED (mpmath, 50 digits, from the `f64` inputs and again from the written unit normal).
- The ellipse's centre `x` went from `0.2068965517241378` to `0.20689655172413773`. The truth is `0.2068965517241379…`, so 4.5 ulps off became 6.5 (3.8 became 5.8 against the written normal).
- The same edit moved the minor semi-axis nearer, from 1.6 ulps to 0.6.

**8. NOTE: the cone search still poses in angles, and one equality went soft.**
- Where: `crates/topo/src/boolean/section_cert/cone_pair_search.rs:783-784, 881-905, 971, 996` and `cone_search.rs:211`.
- Class test gap and silent deviation; confidence sure on the mechanism, likely on the effect; BY-INSPECTION plus a measured rate.
- The row's spec and the body name "the section certificate's cone search" among producers that state their ratio. The search (`cfg(test)`) holds `alpha`, mints by `fixture_half_angle`, and reads kernel cones by `slope.half_angle()`. That method's doc says "No geometry reads it".
- `:886` compares `slope.get() == fixture_half_angle(k.alpha).get()`, which is `k == tan(atan(k))`. That fails for 41 of 200,000 angles in `[0.05, 1.45]` (Python, same libm). A same-aperture parallel pose then reads `directions = 0` rather than `∞`, and is excused from "must answer". On main the test was bit equality of one stored angle.

**9. NOTE: `Interval::cone_foot` reads NaN at the apex.**
- Where: `crates/geom-core/src/interval.rs:1038-1061`.
- Class code; confidence sure; DEMONSTRATED (probe: `at == apex`, inputs in range).
- It is `0/0`, with no fallback such as `f64`'s `.filter(is_finite)`. Main divides the same way, so this predates the unit.

**10. NOTE: `∞` refuses in different classes by scalar.** `f64` says "not a finite number/angle", `Interval` says "not a number", at both doors. It refuses everywhere. Sure, DEMONSTRATED, probably older than the unit.

## The thirteen claims

1. **Held**, by a differential build. One probe (36 revolved cones and frusta: generic, needle, flat, narrow, wide; home and rigidly turned; three brick intersections each) ran on the merge base and on the head at ε = 1e-6, 1e-9, 1.37e-12. Of 148/160/160 rows, zero verdict differences; volumes and areas differ by at most 4e-15 relative. Not covered: STEP, blends, clearance, lean. I did not reproduce the changes at 1.37e-12 and 3e-12 that `work/coneslope/a-turned-cones-rim-…` tables.
2. **Held**, by inspection: every `slope:` binding under another name, every `.get()` followed by trig, every mint site, and the fixture conversions in the diff.
3. **Held for shipped code.** There are four mint sites: revolve, the chamfer and the recognizer state ratios, STEP import an angle. The only shipped `atan` of a slope is `writer.rs:827`. The exception is the test-only cone search (finding 8).
4. **Broken in parts.** Points agree at `f64`, `Interval`, `Dual`. Old-held enclosures are refused (finding 4). Readers overflow and underflow below `2^511` (finding 2). In the old range (`k ≤ 1.6e16`) I found neither, across 18 slopes × 4 points × 6 readers.
5. **Held but for the derivative.**
   - `f64`: at most 0.5 ulp inside `2^±500`, 0.93 ulp outside.
   - Double-double: error at most 0.16 of `SLOPE_ERROR`, and normalised.
   - `Interval`: encloses at all 4,083 points and 3,000 boxes (both signs, straddles, mixed ranges); 2 ulps wide in range.
   - `Dual`: broken in accuracy (finding 1).
   - `Sym`: the author's row only.
6. **Held, with a correction.** No ceiling is raised at the head (26, as on main; only the comment says 28). `running_cos`'s `3u` covers what I measured. One assertion was loosened: containment became containment within `4ε` at `crates/geom-brep/src/props/cone_shape.rs:1085`, with a one-line reason.
7. **Held.** `sine_from` is within 2.4e-16 relative at 36 pairs (needles to 1e-300, flat to 1.6e16 and 6e153), and its enclosures hold. It differs from `α − β` by `Δ³/6`, so decisions agree to first order, and it is the truer displacement.
8. **Held.** 3,099 questions against mpmath: in range, height within 1.2ε, offset within 2.5ε, radial within 0.9ε·ρ, no wrong sign. Every `Interval` reading encloses, at most 29ε wide. Both nappes, the axis and slopes from 1e-20 to 1e150 are fine. The apex is finding 9.
9. **Partly checked.** Python reproduces the round trip: 82 of 8,999 hundredths of a degree move by one ulp, none on a second trip, worst case 1 ulp over 2M random angles. The refusal row was read, not run. The corpus was not run. See finding 3.
10. **Held by inspection.** Both changes only add candidates, to a certified separation and to a bound from below through `site`. Cost was not measured. Tied groups look like at most 9 of 81 starts in symmetric poses, each up to 32 jets.
11. **Held by grep.** The tag is only at `crates/pncad-py/src/tags.rs:1559`; no stub, doc or Python test lists revolve tags. No persisted type holds a cone. The Python suite was not run.
12. **Broken in one place** (finding 7). Held for the 66 cone-face references: I re-ran the dump and `scripts/oracles/cone_face_mpmath.py`, with 0 mismatches and all 66 "holds True". The "neck" volume pin that the body describes equals main's at the head.
13. **Mostly held**: 18 of 22 mutants die (finding 5).

## Deviations from the ruling and the row

- The row's representability "`k > 0` and `1/k > 0`" became `k < 2^511`. Disclosed in the body.
- The cone search does not state its ratio. **Silent** (finding 8).
- The angle door refuses enclosures the old mint held. **Silent** in the body, stated in code (finding 4).
- At least 16 fixtures that hold a ratio go `fixture_half_angle(x.atan())`. **Silent**, tests only. For example `0.5.atan().tan()` is `0.49999999999999994`.
- The recognizer's `IllConditioned` for a cone is gone. Disclosed.
- C9's sentence is back, and the DESIGN `[sizes]` line is re-worded to the ruling.

## Style

Questions exercised: Q1 to Q8. The three that matter most are marked ★.

- ★ **Q4, gated suites do not name the pair's new home** (likely). Every cone's sine and cosine moved from libm into `crates/geom/src/surfaces/cone_slope.rs` and `crates/geom-core/src/exact.rs`. No `gated_to!` list names `cone_slope.rs`, and only `exact.rs`'s own names `exact.rs`. The cone searches (`cone_pair_search.rs:56-68`) list `real.rs` but not the double-double path, so a later edit to `slope_sin_cos` alone would not run them on a PR. This is a class: sweep every gated cone suite.
- ★ **Q1, two double-double `slope_sin_cos`** (sure). `crates/geom-core/src/exact.rs:715` (`k/sec`, `1/sec`) and `crates/geom-brep/src/curve_face/conic_oracle/exact.rs:314` (`k·cos`, own clamped root). The oracle's came first and the kernel's did not replace it. If the oracle is meant to stand apart, nothing says so. The formula is also spelled in three Python oracles under `scripts/oracles/`.
- ★ **Q7, the comparison helpers sit unrowed on the type** (sure). Five arithmetic methods on `ConeSlope` are tested only through readers two crates away (finding 5). I would have given each a closed-form row beside the mint's table.
- **Q1, fixtures with a ratio going through an angle** (sure). 16 sites of `fixture_half_angle(….atan())`, for example `crates/geom-brep/tests/intersect_table.rs:1629, 2586, 3124, 3176`, `crates/mesh/src/memo.rs:2024`, `crates/topo/src/boolean/reduce.rs:11840`. Many more use `let alpha = (…).atan()` in `crates/sweep/tests/`. The body's sweep matched identifiers, not this shape.
- **Q2, an invariant held by a comment** (likely). `crates/geom-brep/src/ssi/enclose.rs:618-620`: "held by its spelling, not by a test". It predates the unit, which re-worded it.
- **Q2, the justification for `FLAT`** (unsure). `cone_slope.rs:23-30` argues at length for the ceiling from the cosine alone; finding 2 is what that argument does not cover.
- **Q3, a row that cannot go red at the slopes that matter** (sure). `the_other_scalars_carry_the_pair` (finding 1).
- **Q3, a loose match** (unsure). `crates/sweep/tests/revolve_errors.rs` ends on `text.contains("session box")`.
- **Q3, a skip** (sure, scheduled). `crates/sweep/tests/a_turned_spindle_body_stays_finished.rs:117` skips turned images under ε = 3e-12. It has a work row, so it owes nothing more.
- **Q5, "the one mint" has seven doors** (unsure): `new`, `given`, `of`, `from_half_angle`, `fixture`, `fixture_half_angle`, `fixture_half_angle_at`. They do funnel into `of`.
- **Q5, an arm that never errs** (likely). `estimate_cone` (`crates/step-import/src/recognize.rs:640`) keeps `Result<_, f64>` and always returns `Ok`.
- **Q6, undisclosed and unscheduled**: the export ceiling (finding 3) and the readers' range (finding 2). The round-trip measurement has a guard (`an_angle_goes_in_and_comes_out`, four ulps). The "2,400 frustums" count in the body has none.
- **Q7, cost** (unsure, not measured). `sin()` and `cos()` each compute both double-double quotients and drop one (for example `crates/sweep/src/blend/reach.rs:820`). `Interval::slope_sin_cos` computes the plain enclosure and up to four double-double pairs per call, even for a point.
- **Q7, the lean's new candidate** (unsure). `crates/topo/src/lean.rs:542` seeks the ruling on the side `e` points to. For a face whose normal points at the axis (a bore), the ruling that leans most is the opposite one.
- **Q7, one refusal for two causes** (likely). `HalfAngleRefusal::Right` also carries "the tangent has no upper end", by a `map_err` that drops the inner refusal (finding 4's wrong label).
- **Q8**: `cone_slope.rs` holds two refusal types and the type in 817 lines. Nothing to raise.

## Ratings

- **Idiom and structure: 4.** One type, one funnel, 4 shipped mint sites, and the new `cone_foot` numerator removes a special case. It loses a point for the duplicate double-double pair and helpers that underflow.
- **Test quality: 4.** Exact BigInt references, mutants named in docs, 18 of 22 of mine killed, and the oracle reproduces all 66 pins. It loses a point for the unrowed helpers, the derivative row and the tied starts.
- **Honesty of docs and comments: 3.** Limits are filed as rows and refusals are typed. But six sentences are stale at the frozen head, two deviations are silent, and docs give the range as "positive and finite".

## What I ran, and what I did not

**Ran** (every build and test through the slot, `CARGO_BUILD_JOBS=2`):
- A printing probe in `geom-core` checked by mpmath at 4,600 bits: 4,083 slopes, 3,000 boxes, 3,099 cone feet, double-double tails, duals.
- An example probing readers and comparisons at 18 slopes and 36 pairs.
- The differential example on head and merge base at three ε.
- A mint table against the old predicate.
- 22 runtime-switched mutants against targeted `geom-core`, `geom`, `geom-brep` filters.
- Baseline with switches off, at the default ε: `geom-core` lib 1,134 pass; targeted sets 21 + 19 + 290 + 323 pass.
- The cone-face dump and its mpmath oracle.

**Did not run**: `topo`, `sweep`, `step-import`, `step-export`, `mesh`, `editor-core` or Python suites; mutants against those; any cost measurement; the author's suites whole.

**Test rows pushed**: branch `<own rows branch>` (commit `8bd43309b`), five rows in three files:
- `crates/geom-core/tests/review_10890_slope_pair_probes.rs`
- `crates/geom/tests/surfaces/review_10890_slope_probes.rs`
- `crates/geom-brep/tests/review_10890_conic_form_probes.rs`

One row is green at the head (two openings against closed forms, sign included; it kills the surviving sign mutant). **Four are red at the head by design**, for findings 1, 2a, 2b and 2c, and each says so in its docs. They are for the fix pass to take or leave, not to land red. I formatted the files with rustfmt after the run and did not re-run them.

**Housekeeping**:
- The commit carries no Co-Authored-By trailer, as the brief asks, and keeps the session line.
- I created a second worktree, `<own directory>`, for the merge-base build, and removed it. `<own directory>` is deleted. `<own directory>` is back at the frozen head, clean.
- I posted nothing on GitHub and changed nothing on the unit's branch.
- By accident I saw the other reviewer's process command lines and directory names in `ps`, `ls` and the slot status (their names). I read none of their files, branches or notes.

**Time**: started 05:25 UTC, ended 07:13 UTC, 2026-12-25, by the machine's clock.
