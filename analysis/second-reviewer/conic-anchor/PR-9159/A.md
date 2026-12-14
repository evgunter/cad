# Reviewer A

# Review of PR 9159 (`conic/anchor`) at frozen head `4f1cd433ea` over base `a9c8ce8769`

**Verdict: NOT-MERGEABLE-AS-IS.** The stored form, the evaluator, the re-seam and the polynomial's bounds stand up to a bit differential and a 60-digit oracle. What falls is what the PR says the form buys: the resolution claim holds only for a part at the origin, and two moved verdicts are pinned on last-bit noise with an oracle that is not the quantity decided.

CI on the head (run 49100220523): test (kernel), test (app), lint (gates and the census step) green; slow set red on two rows, both also red on the base's own head (run 49099315497, same two names), as the PR says.

## MAJOR

**M1. An arc-held carrier's resolution is not "at its arc's scale": it grows with the part's distance from the origin, and the row that says otherwise sits at the origin.** `crates/geom/src/curves/conic.rs:1674` (`readback_length = |P|·speed_hi/speed_lo`), `crates/geom-brep/src/carrier_resolution.rs:52,66`; fixture `crates/topo/src/chord_join/section_end_rows.rs:60` (`far_held`, anchor `Point3::origin()`).
DEMONSTRATED (`review_9159_<lane>_held_resolution_moves_with_the_part`, `cargo nextest run -p geom-brep --test all review_9159_<lane>_held --no-capture`), window ±1e-6 about the anchor, ε/K = 1e-10, semi-axes `(x, 1)`, θ₀ = 0.45:

| x | anchor at origin | 1 m off | 10 m off | 100 m off | same arc centre-held |
|---|---|---|---|---|---|
| 1e4 | 3.6e-15 | 8.9e-12 | 8.9e-11 | **8.9e-10** | 7.2e-11 |
| 3e4 | 3.8e-15 | 2.7e-11 | **2.7e-10** | **2.7e-9** | **2.1e-10** |
| 1e6 | 1.1e-14 | **8.9e-10** | **8.9e-9** | **8.9e-8** | **7.2e-9** |

(bold = unresolved.) For a cylinder's near-axial section `speed_hi/speed_lo = a/r`, so the term is `8u·a·|P|/r`: a part 8 radii from the origin is where the base was, and past that the head charges more than the base (x = 1e4 at 100 m: resolved on the base, unresolved on the head). On real minted sections (`anchor-judge.txt`): best case `8 u·a` at the anchor, against the centre form's 64. So "resolves at every size to 1e6" (`an_unresolved_carriers_pin_is_a_kernel_limitation`) is the fixture's position. Also broken, silently: `carrier_resolution.rs:16` ("the resolution is the same wherever the part sits") and the row `the_resolution_reads_the_window_not_the_origin` (`:533`), which draws only a circle. Confidence: sure.
On 7(b): the term charges `Conic::azimuth`'s reading in unit coordinates, which carries an across-arc rounding `a/b` along the arc; a nearest-point read near the anchor (or carrying the parameter) has no such lever. It is a charge a re-posing removes, and `READBACK_ROUNDINGS = 8` is fitted (the lane's 1.3; I measured round trips up to 16 of that unit on fat ellipses, covered only because the anchor's own term dominates there). Confidence: likely.

**M2. The two rows moved to `BUILDS` are decided on the last bits, and the oracle given for them is not the quantity the gate decides.** `crates/sweep/tests/section_end_poses.rs:76-83,179-185`.
The PR's oracle is the vertex's distance from the plane, `ε(1 − t²/2)`. The pin decides the vertex's distance from the curve's point at the parameter read back, which stands on the vertex's own ruling at height `d`: `ε` to about 1e-10 relative. DEMONSTRATED (`end-pose-eps1e-9.txt`, `end-pose-eps1e-12.txt`): escalations report margins `1.0000000001242e-9` and `1.0000005e-12`; a 1e-6 relative change of `t` flips each verdict, non-monotonically and oppositely for `±d`:
- ε 1e-9, d −1e-9: t = 1e-3 builds; 1.000001e-3, 1.1e-3, 2e-3 escalate `OnPlane`; 9.99999e-4, 5e-4 build. With d = +1e-9: 1e-3 escalates, 1.000001e-3 and 2e-3 build.
- ε 1e-12, d +1e-12: t = 1e-2, 1.000001e-2, 1.1e-2 build; 9.99999e-3, 9e-3, 5e-3, 2e-2 escalate.
- `z0` 0.5, 3, −7.25 flip to another refusal (the pose is on the band edge in `d` itself).
The base refused both signs alike. Confidence: sure that it is bit-dependent; likely that the honest pin is "either".
`a_section_end_reads_the_same_wherever_the_part_sits` (`:616-653`) does not catch this: at ε 1e-9 `at` is `[9e2]` alone, so the new `builds` comparison cannot fail, and an `x0` shift keeps every difference exact. At ε 1e-12 the mirror `d = −ε` is not invariant either: `OnPlane` at x0 ≤ 30, `SectionUnresolved` at 123 and 900.

## MINOR

**m1. Half of a near-axial section's in-box arc gains nothing, undisclosed.** The other point level with the pivot lies at `t = −2θ₀`. There `offsets`' first term cancels (`conic.rs:696`: `c₀·2sin²(t/2) + s₀·sin t = 0` in ℝ), so "nothing cancels … at any phase" is false: on thin ellipses (b/a = 1e-3) the oracle reads 117 `u·(|p| + |p − A|)` at θ₀ = 0.45, t = −0.9, against 1.45 at θ₀ = 0 (about 0.35 `u·a`). The resolution there is `32·(2τ + b/a) + τ ≈ 59 u·a`, the centre form's 64. This is the parameter's own limit (the row's second "shortcut"), but neither the PR nor a filed row says the mirror branch stays at the semi-axis's scale. DEMONSTRATED (`oracle_judge.py`, E145). Confidence: sure on the numbers, likely on reach (both branches lie in the box in the row's own pose).

**m2. On vertex-anchored ellipses (every cone section) the polynomial's bounds move; the PR says only the running point's and the resolution do.** Differential, 2.78 M readings on 1 152 conics (`diff_dump.rs`): values identical to the bit everywhere, signed zeros included; `squared_distance` coefficient bounds up to 2.14×, `noise()` up to 1.44×, `split_second`'s first up to 1.29× (`polynomial.rs:209-212`, the exact phase products are charged). Confidence: sure.

**m3. The general-phase readings are pinned only end to end.** 34 mutants against geom's conic, cover and anchored rows (slow row included): 12 killed, 22 survive (`mutants-geom-results.txt`). Survivors include `anomaly` (a sign), `Position::turned` (a sign; the identity), `turned_magnitudes` (identity; ×1e-3), `squared_distance`'s turn (identity; uncharged), `form` keeping the phase, `azimuth`'s turned `y` (a sign; formed from the full coordinates), `semi_diameters`, `harmonic_in_parameter` (one step for every `k`; turned the wrong way), `principal_anomaly`, `running_principal_anomaly`, `MajorFrame::phase`'s sign, `summand_reach` (three forms), `readback_length` (zero; no ratio), `speed_at`, `speed_over`, `gauge_at`. Downstream (section rows of geom-brep, topo, sweep, default ε): `position_turn_sign`, `azimuth_y_sign`, `anomaly_sign`, `semi_diameters_identity`, the anchor's step and hold are killed (by `split_section_rings`, `section_ellipse_seam_poses`, `reach_split_gate_per_face`, `intersect_table`); `readback_zero` survives there. Not run downstream: the bound mutants, `harmonic_in_parameter` at `k ≥ 2` (the torus), `summand_reach`. Confidence: sure for what ran.

**m4. Rows that re-seam an arc-held fixture kept compiling and lost what they varied.** `carrier_resolution.rs:221` (`sweep` now reads only ±0.5 rad of the anchor at every θ, so the 0.081 worst case says nothing of the rest of a held section); `cover/tests/held_arc_rows.rs:77,81`; `curve_pair/far_graze_rows.rs:73` (its comment, "the anchor's phase is any of the four vertices'", is now false); `conic/door_rows.rs:128,177`; and the PR's own `anchored_resolution.rs:136` and `conic.rs:2932` "seamed near 1.4" columns, identical to "as minted" by construction. BY-INSPECTION. Confidence: sure.

## NOTE

- **n1 (base defect, newly reached by cylinder sections).** `ConicPoly::split_second`'s `rest` about an anchor is `|A|·1.25 + 2|B|` (`polynomial.rs:766`); the remainder `A(κ² − σ²)/2` reaches `2|A|` at `t = π`. The oracle reads the exact remainder at 1.6 of `rest` plus the first degree's bound, at θ₀ = 0 too. `curve_face/pose.rs:2036,2120` charge it to the zero lane's extremes. Sure.
- **n2.** At `Interval` the anchor is 100 to 500 ulps of `|A|` wide unheld, and where the hold engages its box runs `r·w_ξ/|c|` along the axis (tilt 1e-5: phase 6e-7 wide against 2e-9 unheld): the step `r·(ŵ·n)·excess/c` carries `ξ`'s whole width. The filed interval issue does not name the hold. Likely.
- **n3.** With the pivot far past the section (ξ = 50) the anchor is off both surfaces by 50 to 60 `u` of its own size: it inherits `f`'s rounding, as the doc says. Sure.
- **n4.** `half_angle_about`'s error reaches 0.96 of `noise()` at a general phase (0.40 at θ₀ = 0). Inside, with less room. Sure.
- **n5.** One plane and cylinder read at two reaches 0.37r apart are not `same_content` in 1 628 of 2 028 poses. Consumers: `topo/boolean/edge_join.rs:1471`, `region.rs:711`, `attach.rs:443`, `injective.rs:11288`. No wrong reading shown. Unsure.
- **n6 (brief).** The brief's "transitional doors … counted by the census or gated?": they are neither (see Style); and the downstream fast sets exceed a 600 s call here, so the sweep of "the suites around them" is the filtered set named below.

## The claims

1. **HOLDS.** Bit for bit on circles, centre-held ellipses, their re-seams and reversals (sizes 1e-2 to 1e9, centres to 3e8, three frames). `resolution`: by inspection (`+ u·8·0`). Arc extents not dumped (`ArcWindow` is private): BY-INSPECTION.
2. **HOLDS for values; the claim is incomplete** (m2). No signed zero differed, and none reaches a decision that I found.
3. **FALLS as worded** (m1). Beside the anchor: ≤ 1.5 `u·(|p| + |p − A|)` at every phase incl. ±π/2, ±π, b/a to 1e-3, |A| to 3.7e9, a whole turn and its wrap; derivatives ≤ 2.7 `u·speed_hi` (23 `u·|P′|` beside a principal vertex); `azimuth` reads back within 0.25 of `resolution(0, t)` everywhere.
4. **HOLDS.** Re-seam identity, quarter and half turns: four mutants killed. The half turn keeps P(t) to the bit save the zeros at `t = 0`; the quarter turn only to the turned direction's rounding (the PR's rows say the same). `MajorFrame::phase`: one production reader (`pcurve_cache.rs:12766`), right. `seamed_near`: one production caller (`chord_join.rs:2134`), right, its doc stale; fixtures per m4.
5. **HOLDS.** 1 408 ellipses × 21 polynomials: every jet ≤ 0.35 of its bound (0.27 at θ₀ = 0), no `range_over` or `range_over_turn` escape, `extremes_rounded` ≤ 0.11, the pair within 0.18 of `16u·mag`. `rest`: n1. Readers of `(p, q)`: `pair`, `crest`, `slope`, `roots` are in the parameter by the form; the callers of `Conic::along` in `shell` and `surgery` not checked one by one.
6. **HOLDS at `f64`** (2 028 mints: unheld ≤ 2u, held ≤ 7u, `c₀² + s₀² − 1` ≤ 2.5u, `s₀ ≥ √(|c|/2)`); **`Interval`: n2.** Certificate code untouched by the diff. Two statements: n5, UNTESTED for a wrong reading.
7. (a) the sum is sound over my sweep (≤ 0.25); (b) and the scope: M1; (c) not listed as a site: `carrier_resolution.rs prod` stays at 1, `far-centre`, and the gate cannot see a constant.
8. Held pin: M1. `BUILDS`, "wherever the part sits": M2. "Either refusal": honest, but `AXIAL` and `AXIAL_PAST` are now two lists nothing tells apart. Mesh hash: UNTESTED (CI green). Area bar: the widening follows the anchor's enclosure (removing the hold reds that row); a cost, filed.
9. **HOLDS** by compilation and the hosted lint job (census step ran; counts file unchanged). Not re-run locally. `bare-rounding-allowlist.sh` and `conic-centre-reads.sh` pass locally.
10. m3.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 on `conic.rs` (production half read whole, tests in part).

- **Q1. One turn by the stored phase, seven spellings.** `conic.rs:1666` (`semi_diameters`), `polynomial.rs:117` (`turned`), `:209-212` (again, inline, for `Rounded`), `conic.rs:1711` (`harmonic_in_parameter`), `:709` and `:1700` (`anomaly`, running), `:1819-1821` (`azimuth`, turned back), `:822-823` (`anchored_roots`). `Position` re-derives what `semi_diameters` states. Each carries its own sign convention, and m3 shows the signs are unpinned where they are written. Sure.
- **Q7. `ConicPoly`'s general-phase arms are dead.** Its `held` is now `Centre` or `Arc{(1, 0)}` (`polynomial.rs:90`), yet `anchored_roots`, `offset_crests`, `offset_extent`, `split_second`, `harmonics`, `half_angle_about` and `turn_sups` still take any phase. Sure.
- **Q5.** `polynomial.rs:1-9` still describes `κ, σ` as `cos θ − cos θ₀`, formed as `−(2sin²(θ/2) − (1 − cos θ₀))`; `Position`'s field doc says "unit seam". `chord_join.rs:2109` ("a short signed span about the seam") and `:1519` ("the eccentric anomaly … in (−π, π]") are false for a held section. `step-export/src/writer.rs:359-368` ("the eccentric-anomaly parameterization survives unchanged") likewise; the file is right only because it writes no trim parameter. `step-import/src/on_built.rs:383` ("form on its own parameter"). Likely.
- **Q4.** `clippy.toml:29` tells a reader of `Conic::frame` to read `u_ref, v_ref`. Sure. `topo/boolean/join.rs:7252` pairs the principal anomaly with `eval` and is right only while that section is centre-held. Likely.
- **Q6. The transitional doors have no exit.** `principal_anomaly`, `running_principal_anomaly`, `harmonic_in_parameter` "leave with the frame"; no `work/` row names them, `clippy.toml` does not list them, and `plane_basis + semi_axes + principal_anomaly(0)` states the centre form with no counted read. All seven callers today sit beside a counted `frame()`. `READBACK_ROUNDINGS` is a measured constant with no guard at its site (the 1.3 is from a suite that does not re-take it). Sure.
- **Q3.** M2's invariance row; m4; `a_point_beside_the_anchor…` reads `derivative_at(0)` only, where the angle sum is exact. Sure.
- **Q2.** `Conic::readback_length`'s doc reconciles the uncharged centre case in prose ("which holds it wherever the point lies within 64·speed_lo of the origin"). Filed, so recorded only. Sure.
- **Taste.** `MajorFrame::phase` is now two different things by placement (a quarter-turn flag, or a general angle through a bare `atan2`), with one reader; `major_first` already replaced its other use. Unsure.

## What ran

- Bit differential head against base: `diff_dump.rs`, 1 152 conics, 2 781 216 lines.
- 60-digit oracle: `oracle_dump.rs` + `oracle_judge.py`, 1 408 arc-held ellipses (11 phases × 4 anchors × 2 frames × 4 sizes × 4 ratios), 33 parameters each.
- Cylinder mint: `anchor_probe_it.rs` + `anchor_judge.py`, 2 028 mints at `f64` and at `Interval`.
- End poses at ε 1e-9 and 1e-12: `end_pose_probe.rs`.
- Mutants: 34 on geom (243 rows each), 7 downstream (487 rows each; baseline red only on the base's torus row).
- geom's fast set on the head: 716 passed.
- Sources and outputs: branch `<own rows branch>` (head `<sha>`), `analysis/conic/<own probe dir>/` (this report is `report.md` there). Candidate suite rows: the held-resolution table (red today) and the oracle judge's general-phase jets.

Not checked: the full kernel suites locally; `Interval` residuals against the oracle (widths only); the mesh row against the base; the census re-run; `Conic::along`'s callers; the ε 1e-12 and nightly rows under any mutant. I did not read the other lane's branch or any review comment.

---

## Addendum, sent by the same reviewer after the report

Your pacing note reached me after the report was delivered; the report stands as sent. Two addenda:

1. Branch `<own rows branch>` is now at `<sha>` (the report quoted `<sha>`): it also carries the probes as mounted in the three `tests/all.rs` roots. Everything is pushed; no mutant is running and the tree is clean. The dump probes read their output path from an env var (`R9159_DUMP`, `R9159_ORACLE`, `R9159_ANCHOR`) and fail without it, so they are not suite rows as mounted.

2. UNTESTED downstream mutants and how to run them. Driver: `analysis/conic/<own probe dir>/run_downstream.py` (applies one textual mutant, runs the filtered rows, restores the file; about 10 min each on 4 cores). From the repo root at the frozen head:
   `python3 analysis/conic/<own probe dir>/run_downstream.py <name> [<name> …]`
   (it imports the mutant table from `run_geom_mutants.py` beside it; results append to `results-downstream.txt` in that directory).
   Unrun names: `position_turn_identity`, `turned_magnitudes_identity`, `turned_magnitudes_zero`, `sqdist_turn_identity`, `sqdist_turn_uncharged`, `form_keeps_phase`, `azimuth_y_from_full_coords`, `major_phase_sign`, `harmonic_single_step`, `harmonic_wrong_way`, `principal_anomaly_identity`, `running_anomaly_identity`, `summand_reach_no_offsets`, `summand_reach_no_anchor_term`, `summand_reach_centre_value`, `readback_no_ratio`, `speed_at_no_phase`, `speed_over_no_phase`, `gauge_no_phase`, `anchor_other_side`, `anchor_xi_sign`.
   Its filter is the section rows only: geom-brep `^carrier_resolution::|plane_cylinder|tilted_section|section_tables`, topo `section_end_rows|seam_rows|presentation_rows`, sweep `^section_end_poses::|^split_section_rings::|^section_ellipse_seam_poses::|^reach_split_gate_per_face::`. For the two `harmonic_*` and `running_anomaly_identity` that filter reads nothing relevant (they are the torus harmonics and jet in `implicit.rs`): add `package(geom-brep) & test(/torus/)`. `readback_zero` survived at default ε; its rows are at ε 1e-12: rerun with `CAD_TOLERANCE_EPS=1e-12` and `test(/^section_end_poses::/)`.
   Correction to the driver's output: it labels a run KILLED when only the base's torus row (`a_torus_section_read_square…`) fails; `readback_zero` is such a line and is a survivor, as the results file notes.
