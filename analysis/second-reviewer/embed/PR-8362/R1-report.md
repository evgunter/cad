# Review of PR 8362 `embed/joint-lift` at `4c77762e30` (full: claims + style lane)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The code is sound for its one production reader; what needs fixing is a claim that is wrong (two verdicts turned, not one), four mutants no row catches, a gap in the new `is_uncertified`, and several doc sentences.

Probe branch: `origin/embed/joint-lift-review-a83f5a` (`159e9fe0f`): mutants switched by `REVIEW_MUTANT=<id>`, probe rows named `review_probe_*`. "Head" below is that branch with no mutant on (the switch is inert when unset).

## MAJOR
None.

## MINOR

**m1. Two pinned verdicts turned, not one** (claim 6; doc or claim only; DEMONSTRATED). With 6b reverted (mutant a7), `review_probe_pole_slit_overlaps` prints `[PositiveArea, TouchingBoundary]` at 6 **and** at 10 periods; the old row's `else` arm expected both. The PR body, the unit's row, the `two-definitions` row and the charttail note each say "one verdict … 6 periods". Both new verdicts are right by a measure off the lift: at 5, 6 and 10 periods the body's vertices are the twin's bit for bit and the surfaces print equal, so each face is asked against itself.

**m2. Four mutants survive every row** (claim 8; test gap; DEMONSTRATED; each run over the 85 rows of the filter under "Mutants" below):
- b1, `lift_run_way` answers `InRun` where either sign is not shown: green. No row has a zero or straddling rate. My probe shows the head reads `Reverses` there (zero rate at both scalars; straddling and uncertified `[1,1]` at `Interval`).
- b5, `enclosure()` drops `entering`: green. At the row's cut `point == entering`, and its corner is exact, so the term is never the one that widens the hull.
- b3, the length assert removed: green. No row hands a set of another length (my `should_panic` probe is the only catch).
- b6, `Sym::is_uncertified` answers `false`: green. No pin at `Sym`.

**m3. `is_uncertified` reads the value channel only at the dual** (claim 2; code; DEMONSTRATED). `Dual::new(Interval::zero(), sqrt([-1,0]))` (value a certified `[0,0]`, derivative an uncertified `[0,0]`) has `plain_constant() == Some(0.0)` and `is_uncertified() == false`, and a harmonic image with that coefficient holds a line. `Dual::plain_constant` (`dual.rs:937`) reads the derivative's zero by bounds alone, which is the hole this PR closes for the value. Not shown reachable in production.

**m4. The certified zero is applied at one of the zero tests on this path** (claims 1, 2; code; BY-INSPECTION). `chart_region.rs:2726` (`exact_zero(a) && exact_zero(b)`, bounds alone, same function the PR edits) takes the uncertified `[0,0]` image that `coordinate_line` now refuses and reads it as straight. Same class, structure read off bounds with the decoration unasked: `Pcurve::stretched` (`pcurve_cache.rs:1743`), `cover.rs:1585`, and the other readers of `plain_constant` (`link.rs:4178`, `geom/curves.rs:241`, `spline/weights.rs:95`). The held value and the rate are not asked either: an image whose held `c` is uncertified holds a line (probe).

**m5. `singular_joints`' structural shortcut is not the walk's reading** (claim 4; code; BY-INSPECTION). `lift.rs:667` answers all-off where `singular_points` is empty. `singular_at` (`decision.rs:1123-1140`) answers `Collapsed` or `Undecided` on a spline chart with no collapsed side whose `u` reach is under or in the band. So "a joint the mint decided as a turn reads on it here" is false for that arm. Degenerate nets only.

**m6. At the symbolic scalar a cylinder ruling still holds no line, and nothing pins or files it for the lift** (claims 1, 7; contract; BY-INSPECTION on the PR's own count). The 82 images are true coordinate lines that the landed definition misses because their zero is no literal. So at `Sym` a cylinder face's corners are not meets, `runs` answers `NotHeld`, and `pcurve_entry` falls to its `exact_zero` arm: the reading differs by scalar. "Moot" holds for the withdrawn ruling (no stored image has a constant channel beside a truly non-linear one), but the count found a different defect. The SELECT filing covers `harmonic_row` only.

**m7. "`PcurveCache::certify`, the only constructor of a stored row" is false** (claim 7; claim only; BY-INSPECTION). `stretched` (`pcurve_cache.rs:5673`, read by `transform.rs:721,767`), `mirrored_v` (5722, `revert.rs:393`), `restated`, and `certify_fitted/general/projected` build rows without it. A stretched ruling was outside the probe.

**m8. Doc sentences false on the head** (claim 11; doc):
- `Joint::point` (`lift.rs:390-391`), "the entering image's own value everywhere else": at a `Singular` joint between a column and a row the point is the meet (probe: point `(1, 1)`, entering `(0.875, 1)`). `corner()` never asks `singular`. DEMONSTRATED on stated rows; I found no body that reaches it.
- `JointKind` (`lift.rs:360-362`), "never off a value": `InRun` against `Reverses` is a `k_stats::prove` of each rate, a value read that is logged as a decision.
- `JointKind::InRun` (`lift.rs:365`), "two images of one line": the code compares the axis, never the value.
- `runs`' "# Panics … `singular` is another lift's": a one-row lift takes a set of any length through `runs` (probe: seven flags, `Ok(1)`).
- `Real::is_uncertified` (`real.rs:610`), "did the value's expression leave its domain somewhere?": `false` at an `f64` NaN, which did.
- `Joint<Interval>::enclosure` (`lift.rs:403-407`), "the one reading … a reader in enclosures holds": no production code calls it; `joint_defect` at `Interval` reads the three separately.

## NOTE
- **n1.** No production reader sees a harmonic image through `runs`/`JointKind`: `rectangle_patch` gates on iso variants first (`quad_lane.rs:1246`), so the pole and reversal breaks on analytic charts are exercised by pins only. `trim_rectangle` regroups by axis and exact value (`quad_lane.rs:1512`), so the new breaks change nothing it returns (probe: flagged pole == unflagged at all three starts; a cut at the closure reads the square at both scalars).
- **n2.** The `Indeterminate` from `singular_joints` is mapped to a static `QuadratureUnsupported` (`quad_lane.rs:1307`): typed, no recourse, payload dropped.
- **n3.** The sweep meet row alone is 0.52–0.56 s here (PR: 0.35–0.37 s). Slow set either way.
- **n4.** The PR body lists sweep's two default-ε reds and seven at 1e-12 without names, so I could not run them on both trees.
- **n5.** The tour walk asks `clearance::embedded` at `f64`. This diff reaches it only through body construction, since `is_uncertified` is constant `false` there, so "87 lines equal" says little about the unit.

## Claims
1. **Held.** Every lift path reads `Pcurve::coordinate_line`. `held_line` callers are as listed, except that `replace_face::iso_image_row` matches the `IsoLine` variant and does not call it. `rectangle_patch` and `pcurve_entry`'s lower arm decide their own way (n1, m4).
2. **Partly falsified** (m3, m4). `f64`, `Interval`, `Sym`, `Probe` are right; the dual is not. Applied to every zero the definition reads (constant channel's a, b, l; moving channel's a, b). No `Real` implementor exists outside `geom-core` in any root (grep; other roots not built). The pin's witness `sqrt([-1,0])` is honest. Shape: see Style S1.
3. **Held in code, under-pinned** (m2 b1). Kinds agree at `f64` and `Interval` on every probe. Zero or unshown rate reads `Reverses`. One image closed: `[InRun]`, one run. Two there and back: two runs. Open run: `Unjoined` first. Winding loop: five runs. Rows a rounding apart: one run (sweep foot-parallel row), but the run has no line of its own (spec deviation below). `trim_rectangle` is the only reader of `runs`: a needless break is harmless, a wrong join cannot mislead it (n1). `trimmed_face` reads no runs.
4. **Held, with m5.** No other constructor: private field, no `Default`, test door is `cfg(test)`. `Clone` exists; a set reused on another lift of the same length passes, and is unreachable (one caller, one lift). Octant at a band holding √2: `Err(Indeterminate { predicate: "chart_singularity_at_vertex", .. })`; the one caller turns it into n2. Not reachable for a body minted at the same band, since the mint's walk reads the same incidence first.
5. **Held.** `joint_defect` reads the same three expressions as before. 48 sweep rows reach it (2146 joints: 2052 `Corner`, 88 `InRun`, 6 `Singular`), all green; six: `a_split_and_reminted_loft_holds_its_volume::…at_f64`, `degree1_loft_slabs::the_walls_struts_and_rings_are_one_per_slab`, `pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only…`, `m7_skin_integral::nonuniform_prism_loft_body_matches_the_derived_volume`, `m6_loft_body::loft_walls_store_exact_iso_pcurves`, `a_loft_computes_its_walls_in_t::a_loft_at_a_dual_over_an_interval_carries_the_sections_tangent`. The hull holds its three readings; it carries no certificate envelope, so it is not an enclosure of the vertex's true chart point.
6. **Verdict right, count wrong** (m1). The re-stated row is not weaker: it pins `PositiveArea` on both faces at all three counts. Nothing checks an image's own end against the meet in `chart_region`; the bound is the row's certificate. Control confirmed `TouchingBoundary` on head and under a7. Second controls: the topo fast set (4766 rows) is green on head and differs under a7 by the pole-slit row alone, so every other `TouchingBoundary` row holds either way.
7. **Partly falsified** (m6, m7).
8. Author's seven all red on their named rows. Against the sweep pins: a2 reds the octant row, a5 reds all three, the other five leave them green. Mine: b2 (`singular_joints` empty) reds the octant row; b4 (closure always joined) reds three topo rows; b7 (`pcurve_entry` takes the joint for any image) reds `chart_region::tests::the_tilted_cut_exclusion_is_typed_at_body_level`; b1, b3, b5, b6 survive. Vacuity: three of the sweep row's five equalities compare `Lift::joint` with the calls it is made of, and "a corner is the meet" re-reads `corner()`'s inputs. What can go red there is "no corner on a {kind}", the held-coordinate check and runs-against-kinds. `bodies()` drops a pose that does not build (`:280`); all four build at both scalars today.
9. **Held where checked.** Alone, three runs each: meet row 0.52–0.56 s, foot-parallel 0.13–0.14 s, octant 0.03–0.04 s; edited pole-slit row and the topo and geom-brep rows ≤ 0.02 s. Moving the meet row costs the fast gate its only built-body corners on cylinder and torus and the disc at `Interval`. Base reds on both trees: the two topo guards, same payloads. Injectivity suite on head at default ε: 148 of 148. Not checked: the timings' sums, 1e-6 and 1e-12, and the tour (its release build had not finished after 29 minutes here and I stopped it; see n5).
10. **Held.** My sweeps (the `loop_lift` door; variant matches and private zero tests) found no joint reader the PR missed. `Body::loop_lift` is a door to `Lift::read` the pattern cannot match; behind it are `clearance.rs:7072,7089` (elements) and `demos/tour/src/uvdump.rs:282` (images). `mesh/walk.rs:1116` reads a row's own entry `u` on closed charts, a third reader through the map beside the two the charttail row names.
11. See m8. `HeldRun`'s and `replace_face`'s docs read true.
12. Rows say what was measured, except "one verdict" (m1) in three of them. The SELECT filing is P3 like its siblings; `work/README.md` puts "two implementations of one underlying logic" at P1 (unsure). `work.py lint` ok. Left open with no row: m6.

## Style
Exercised: Q1, Q3, Q4, Q5, Q6, Q7, Q8. Q2 by reading only (no blame). Read in full: `lift.rs`, both new test files, the diff of every other file, the unit's row. Not read in full: `quad_lane.rs`, `chart_region.rs`, `pole_slit_tests.rs`, `real.rs`, `clearance.rs`, `injective.rs`.

- **S1** `real.rs:620`, `interval.rs:250`, `real.rs:2411`. A third "is this certified" beside `Interval::is_certified` and `CertifiedEnclosure::certified_bracket`, and they disagree at an `f64` NaN. The dual is deliberately absent from `CertifiedEnclosure` (DL1); this method gives a dual a certification answer. `SpanLocate::plain_constant`'s own contract ("the f64 this value IS, nothing else carried") looks like the home. *likely*
- **S2** `lift.rs:606` against `lift.rs:828`. `kind()` and `corner()` each decide "a row meets a column"; only one asks `singular`. Two decisions of one joint in the type built to make it one. *sure*
- **S3** `lift.rs:389`, `fuse.rs:16`, `body.joint(he)`. A second `Joint` type in the crate, and `lift.joint(i, s)` beside `body.joint(he)`, which return different things. *sure*
- **S4** `lift.rs:402-417`, `lift.rs:364-383`. `enclosure()` and the `Corner`/`Singular`/`Unheld` distinctions have no production reader; built ahead of the unit that will use them. *sure*
- **S5** `lift.rs:372`. `Reverses` names a not-shown way too. *likely*
- **S6** `quad_lane.rs:2013`, `:3219`. The collapsed-side rows state "none singular" of a chart with a collapsed side, the thing `SingularJoints`' doc says no reader can do. *sure*
- **S7** `an_iso_image_holds_its_line.rs:558-620`. The generic half restates main's row at `:119` in the same file; only the last twenty lines are new. *sure*
- **S8** `chart_region.rs:2703-2705`. An `Ok` arm became `unreachable!`, resting on `held_line` being total for iso variants. *unsure*
- **S9** `lift.rs:554,563` and `quad_lane.rs:1686`. Each joint's kind is decided twice per face, two logged `prove` calls each. *likely*
- **S10** `lift.rs:655-669`. `singular_joints` reads the face's stored chart; `Lift::decided` takes its own `surface` for mid-operation readers. A decided lift asked here reads another chart or panics. No caller today. *unsure*
- **S11** `the_lift_reads_one_held_line.rs:280`. `filter_map(.ok())` hides a pose that stops building. *sure*
- **S12** `pole_slit_tests.rs:1418-1437`. The row now computes its expectation with the function under test and then pins it; fine, but the doc lost the measured account of why 6 periods differed. *unsure*
- **S13** PR body and the unit's row. "1928 vertices by at most 8.9e-16", "0 indeterminate" and "82 images, 0 of 5827" carry the "moot" ruling and the no-new-refusal claim, with no guard that goes red when one stops being true and no reason given at the claim site. *likely*
- **S14** Coupled ground. Each seam's change is small. Not said in the body: `rectangle_patch` gained a `band` parameter and a new refusal text; `interval.rs` and `dual.rs` are edited but absent from the Seams list; the iso arm of `pcurve_entry` now panics instead of answering. *sure*
- **S15** Class (m4): structural-zero tests that read bounds without decoration; I would look at every `plain_constant() == Some(0.0)` and `structure_bracket() == Some((0.0, 0.0))`. *likely*

## Spec deviations
- Reported: item 1 landed elsewhere as `Pcurve::coordinate_line`; the certified zero added.
- Not reported: "one run, its line the enclosure of its members' stated lines" (the row's Measured) is not built, `HeldRun` has no line. Spec 1's "each is measured before and after" was done for `quad_lane` and `chart_region`; `spline_trim`, `replace_face`, `spline_known` were dispositioned by reading.

## Rubric
- Idiom and structure: 4. Small, private-field mint, one decision for runs; marred by S1, S2.
- Test quality: 3. Author's mutants all bite; four of mine survive and the sweep row's equalities are mostly self-comparisons.
- Doc and comment honesty: 3. Six false sentences (m8) and a miscounted verdict (m1).

## Mutants (probe branch, `REVIEW_MUTANT=<id>`)
Filter: `(test(joint_kind_rows) | test(an_iso_image_holds_its_line) | test(a_body_stated_periods_off_reads_downstream) | test(the_lift_reads_one_held_line) | test(r2_flush_cylinder_seat) | test(trim_rectangle_rows) | test(/^chart_region::tests/)) & not test(review_probe_)`, `--profile ci --ignore-default-filter`, 85 rows, all green with no mutant.
- a1: same axis and both signs shown but different reads `InRun`. Red: `two_rows_running_opposite_ways_are_two_runs`.
- a2: `kind` skips the singular test. Red: `two_meridians_meeting_at_a_pole_are_two_runs`, sweep `the_octants_meridians_are_two_runs_at_its_pole`.
- a3: `kind` takes the last row as arriving at joint 0 of any whole loop. Red: `a_loop_that_winds_joins_no_run_at_its_closure`.
- a4: `enclosure` returns before hulling `arriving`. Red: `a_joints_enclosure_holds_its_point_and_both_values`.
- a5: `coordinate_line` returns `None` for every harmonic. Red: both geom-brep rows, topo meet and pole-slit rows, all three sweep rows.
- a6: `zero` drops `!is_uncertified()`. Red: `a_coordinate_lines_structural_zero_is_certified`.
- a7: `pcurve_entry`'s early return skipped for `Harmonic`. Red: the pole-slit row.
- b1: either sign not shown reads `InRun`. Survives.
- b2: `singular_joints` takes the no-singular-set return on every chart. Red: sweep octant row only.
- b3: length assert removed, a missing flag reads off. Survives.
- b4: as a3 for open runs too. Red: the three topo run rows.
- b5: `enclosure` starts from `point` alone. Survives.
- b6: `Sym::is_uncertified` is `false`. Survives.
- b7: `pcurve_entry` returns the joint it is passed for any image. Red: `chart_region::tests::the_tilted_cut_exclusion_is_typed_at_body_level`.

## Executed against read
Executed: gate-profile build of head, probe branch and base (`geom-core`, `geom-brep`, `topo`, `sweep`); 14 mutants over 85 rows; 10 probe rows; topo fast set on head and under a7; 168 sweep volume/quad/loft rows with a joint log; the injectivity suite on head; two base-red rows on both trees; timings alone. Read only: everything else, including hosted CI, clippy, doc gate, other roots, the three-ε runs.
Wall-clock: about 1 h 50 min on the box's clock (09:20 to 11:10 UTC).
