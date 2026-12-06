DELTA REVIEW: PR 8362 `embed/joint-lift` @ 42a1aecdf4 (unit = `4840536970...42a1aecdf4`). Probe branch: `embed/joint-lift-review-c1caeb-delta` @ 901fbdf862. I started it fresh from 42a1aecdf4 beside my first-round branch, not merged into it. Its mutants are env-gated (`JL_MUT=<name>`), its probes are `crates/topo/src/pcurves/review_c1caeb_delta.rs` and `crates/topo/src/chart_region_review_c1caeb.rs`, and everything was built once at the gate profile. No PR.

## Verdict: APPROVE-WITH-FIXES
The fix pass closed every finding I raised, and it minted no fresh instance of them. One finding is new to this round (MINOR-1): after the pass, the new centre has no production reader. That is a decision about scope, not a correctness defect. The rest are claim and doc corrections. There is no MAJOR.

## MINOR
1. **No production reader of the new centre** (claim 6). BY-INSPECTION (grep over `crates/`); class: contract or API.
   - `Lift::joints`, `LiftJoints::as_slice`, every `JointWhole` field, every `JointKind` variant, `Lift`'s new `surface` field and `Lift::runs` are read only by `joint_kind_rows.rs` and the sweep pins.
   - `runs` was main's API with one production reader, `trim_rectangle`. After F2 it has none, so the unit changes a main signature, `runs()` → `runs(&LiftJoints)`, for test readers and "the next unit".
   - The unit's row says so ("No reader of the kinds lands here"). The fix brief's Not-taken covered the kinds only, not `runs`, `joints` or `surface`. Every `Lift::read` now clones a `Surface` that only `joints` reads; NURBS is an `Arc`, so the cost is small.
2. **Measured claim falsified: "vertices move by at most 8.9e-16"** (claim 11). DEMONSTRATED; class: claim only. The claim is in the charttail note and the `two-definitions` row. My probe extracts the minted polygons of four curved bodies (cylinder patch at 0 and 6 periods, slit cap at 0 and 3) on the head and with main's `pcurve_entry` (`JL_MUT=a7`). Of 26 vertices, 25 are bit-equal. One moved: `cylinder patch 6`, face 2, the seat corner of the turned verdict, `0x400921fb54442d20` → `0x…d18` (π exactly). That is 3.55e-15, which is 8 ulp, and the re-stated row's doc says "4 ulp at 6". Neither number matches this measurement.
3. **Another loop's joints of equal length pass** (claim 3). DEMONSTRATED (probe q1); class: contract.
   - The cap body's sphere loop and the cylinder patch's loop both have 4 rows. Each takes the other's `LiftJoints`, and `runs` answers the other's grouping: `[1,1,1,1]` instead of `[2,1,1]`, and the reverse.
   - One lift read at five bands (1e-9 to 1e-1) gives the same kinds (q2).
   - No production reader exists (MINOR-1), so the length check is enough for what exists. The type does not tie the joints to their lift.
4. **Mutant X2 survives** (claim 8). DEMONSTRATED; class: test gap. X2 makes `joints` read the face's stored chart instead of the lift's `surface`; no row goes red. Every row's lift comes from `Lift::read`, where the two are the same. `Lift::decided` is called with another surface in production (`cover.rs:800` passes a cone), but no row reads `joints` on a decided lift. "On the chart the lift was lifted on" is unpinned.
5. **The sweep row's SKIPPED is keyed on prose and stays silent in CI** (claim 9). BY-INSPECTION; class: test.
   - The arm is `Err(e) if band().zero() < 1e-11 && e.contains("pcurve_envelope")`. It matches a substring of a `Debug` string ([[refusal-text-is-not-cause]]).
   - It is not gated on the scalar, though the comment says "at `Interval`".
   - It uses `println!`, which nextest hides for a passing test. It is not `test_utils::loud_skip_marker!` (§8 names that macro, which is feature-shaped).
   Every other `Err` panics.

## NOTE: claims answered
1. Held. `geom-core` and `geom-brep` have no diff from main. `git grep` finds no `is_uncertified` and no "certified zero" in the unit's files or the PR body, apart from "Gone with…". The SCALAR filing names all seven readers and the dual's two channels, and gives the witness and the deleted pin as text. P3/M with `design: true` is right.
2. Held, with one residue.
   - `joints_on` decides each kind once. The point follows the kind (pinned by e1, X3 and X4).
   - `joints_stated_for_tests` is `cfg(test)`.
   - E4 holds by construction: a chart with no singular set and no spline net reads none; any spline net reads `singular_at`.
   - The residue: `corner()` still decides "a row meets a column" with no incidence, for `joint_point`, `exit_point` and `stored_corners`. So at a `Singular` row×column joint, `JointWhole::point` (the entering value) and `joint_point` (the meet) answer differently. The `JointWhole` doc says so (style S1).
   - `joints()` on a `Lift::read` of an empty loop on a pending chart panics with the message "a stated lift…". This is by inspection only; that state may be unreachable.
3. See MINOR-3.
4. Sound by vacuity: no production reader of the kinds or `runs` (MINOR-1). Readers at f64 and at `Interval` of the same stated loop differ as pinned by `a_way_not_shown…`. A one-row loop reading `InRun` to itself is pinned.
5. Held. `trim_rectangle` groups as main does on every input I traced. Main's order was runs by axis with the closure merged where the first and last runs share an axis, then `held` splits by value. The head rotates `start` past the trailing rows of `axis(0)`, which is the same order, and has the same refusal. I traced a closure inside a side, a side of one row, two non-adjacent sides on one axis and value (consecutive merges only, as main), and n = 0 or 1, where `start = 0`.
   - `rectangle_patch` and `joint_defect` are main's, with no diff.
   - Leftovers: a bare `{ … }` block in the `held` loop, and "run" vocabulary in the comment at `quad_lane.rs:1513` and in the docs of `Piece` and `side`, though the function no longer reads runs (style).
   - Nothing reads both `runs` and `trim_rectangle`.
6. See MINOR-1.
7. Held and re-taken. With main's `pcurve_entry` (a7), 6 and 10 periods both read `TouchingBoundary`. The row now also asserts `twin_reads` are all PositiveArea, so it goes red if the twin's own reading moves. Both controls are green on the head and under a7: `r2_flush_cylinder_seat…` and `mate5_cyl_eps_rung::a_half_period_tie…`.
8. Results are in the mutant table below. e1: commit `5c36ec0741` moves the stated row's entry from u = 1.0, which equalled the meet so the row could not see the mutant, to u = 1.5. That fixes a degenerate fixture; the row was not bent to the mutant, because it now pins the doc's property.
9. Held, apart from MINOR-5. The kept assertions go red under X4 (a corner's point taken as the entering value) and a5. `quad_lane`'s collapsed rows and `an_iso_image_holds_its_line.rs` are main's.
10. Docs are true on the head, apart from MINOR-2 and the "4 ulp". The `JointKind` and `Reverses` docs now say "proved sign" and "either". The `trim_rectangle` doc is fixed. The unit's row says "What else moved: nothing measured… against main", while the brief says the author's before/after measures on this head are still running, so that sentence is ahead of its evidence.
11. Polygons: as MINOR-2. Joint defects equal main's by construction: `joint_defect`, `rectangle_patch`, `joint_point` and `corner` are main's code, with only doc lines in the diff. I did not log the volume certificate.

## Mutants (all built; rows that went red)
| Mutant | Red rows |
|---|---|
| b1, an unshown way reads InRun | `a_way_not_shown_breaks_the_run_at_its_own_scalar` |
| b2, incidence off by structure everywhere | `a_caps_pole_joint_reads_singular`; sweep octant |
| b3, length check removed | `another_lifts_joints_are_refused` |
| e1, the point read off the lines whatever the kind | `a_singular_joints_point_is_the_entering_value` |
| a2, singular break removed | caps-pole, singular-point, two-meridians; sweep octant |
| a7, main's `pcurve_entry` | `only_an_image_on_a_coordinate_line_enters_at_its_joint`; pole-slit |
| X1, a kind decided from rows n−2 and 0 at the closure | harmonic-meet (topo), winds, two-meridians; sweep octant |
| X2, `joints` reads the face's chart, not the lift's | **SURVIVES** (MINOR-4) |
| X3, `point` takes the arriving value at Singular | singular-point |
| X4, a corner's point is the entering value | harmonic-meet (topo); sweep harmonic-meet (slow) |

## Claim 12: my first-round findings
| Finding | State |
|---|---|
| M1, two verdicts turned | Fixed everywhere. The residue, MINOR-2 ("≤8.9e-16" and "4 ulp"), is new to this round. |
| M2, the certified zero at one reader of five | Not taken as a fix: removed and filed whole on SCALAR. The reason holds. |
| M3, the dual's derivative | Filed (SCALAR). The reason holds. |
| M4, surviving mutants | M1 and M3 now red (b1, b3). M5 and M6 are moot (their code is gone). |
| M5, the length check | Fixed at the door (`own`, `should_panic` row). Equal-length joints of another loop remain accepted (MINOR-3). |
| M6, the `Joint::point` doc | Fixed in code (the point is read off the kind) and pinned. |
| M7, "never off a value" | Fixed (docs state the proved sign and "either"). |
| M8, an inert incidence and a new refusal | Fixed: `trim_rectangle` asks none. The consequence is MINOR-1. |
| S1–S3, the zero vocabulary | Moot (removed). |
| S4, the length-tied set | In part: one record now carries the kinds, still tied by length. |
| S5, S6, S7, S8, S10, S12, S13 | Fixed, or moot where their code went. |
| S9, identities and silent drops | Identities fixed. Drops fixed apart from MINOR-5. |
| S11, docs | Fixed. |
| S14, the SELECT header | Fixed. P3 is argued in the row. |

No fix minted a fresh instance of the defect it closed. The nearest thing is that the one decision of a joint now lives beside `corner()`'s second decision of "a row meets a column" (S1), and the doc discloses it.

## Style (questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8 for `lift.rs`'s diff and its readers)
- S1 `lift.rs` `corner()` against `joints_on` and `kind`: two deciders of "a row meets a column", one asking incidence. The readers split like this: `chart_region`, `spline_trim:840`, `spline_known:151` and `quad_lane` (`joint_defect`, `trimmed_face`) read `joint_point`/`exit_point`; `replace_face` reads `stored_corners`; only tests read `joints`. So the old accessors carry every production job and the new record carries none. likely.
- S2 `lift.rs` `Lift.surface: Option<Surface<T>>`: it is `None` only for stated lifts, and `expect` turns that into a panic. An invariant held by convention, with a field that only test readers use. likely.
- S3 `quad_lane.rs` `trim_rectangle`: the bare `{ }` block left from the deleted inner loop, and "run" vocabulary (comment ~1513, the docs of `Piece` and `side`) for a reader that no longer reads runs. sure.
- S4 the sweep row: the SKIPPED arm keys on `Debug` text, and its comment's scalar condition is not in the code. sure.
- S5 `joint_kind_rows.rs`: `two_meridians…` and `a_caps_pole_joint_reads_singular` and `a_singular_joints_point…` each build a pole fixture their own way (stated, built, stated). It is three spellings of "at the pole", but each pins a different property; not a restatement. unsure.
- S6 `lift.rs` `joints` doc: the paragraph defending why the band is unused off the singular set argues for the construction rather than stating the invariant. Mild. unsure.
- S7 `LiftJoints` exposes only `as_slice`. Readers index by row, and `runs` re-checks the length on each call; there is no `get(i)` or iterator. Taste. unsure.
Q8: I read `lift.rs`'s diff whole, plus `before`, `after`, `corner`, `joint_point`, `stored_corners` and the constructors. I did not read the rest of the file again (unchanged since the first round). I read `joint_kind_rows.rs` from its rows at 270–413 and its helpers at 1–100, but not its rows at 100–270, and the sweep file through its diff.

## Rubric
- Idiom and structure: 3. The one record is clean and `trim_rectangle` is back to main's single grouping. But the new centre has no production reader and sits beside the old accessors (S1).
- Test quality: 4. Every mutant but X2 goes red. The identities are gone. The skip is prose-keyed.
- Doc and comment honesty: 4. The docs are true apart from the "4 ulp" and the "≤8.9e-16" claim, and a "nothing moved" that is ahead of its measurement.

## Executed vs read
Executed:
- the gate-profile build of topo and sweep (12 min);
- 10 mutants against the topo rows (`joint_kind_rows`, `pole_slit`, `quad_lane`, `lift_rows`, `joint_point_rows`, `chart_region::tests`, the two controls) and against all three sweep pins, the slow one included;
- probes q1 and q2;
- the polygon differential of the head against main's `pcurve_entry` on four bodies.
Read only:
- the filings and rows, `trim_rectangle` against main, and the PR body;
- not run: a main build, a volume-certificate log, the tour, hosted CI.
Wall-clock: 15:28 to 15:56 UTC, about 28 minutes. My harness does not show tokens.
