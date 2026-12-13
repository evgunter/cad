REVIEW PR 9159 (conic/anchor) at FROZEN HEAD 4f1cd433 — lane r2. Diff judged: a9c8ce8769...4f1cd433.

**Verdict: NOT-MERGEABLE-AS-IS.** The anchored form itself is sound: the evaluator, the running point and the f64 cylinder mint hold against a 50-digit oracle, and the census and gates are green. But on real plane×cylinder sections the new resolution reads worse than the base's wherever the part is not near the world origin, and on the second in-box branch at any position. So the P1 row's promise ("far-centred sections resolve") holds only at the origin, and verdicts that resolved on the base regress to kernel limitations. Separately, the squared-distance polynomial's jet bounds under-cover at general phases.

Probes and outputs: branch `conic/review-9159-r2` @ 524782a0, `analysis/conic/review-9159-r2/` (README lists each one).

## Findings

**MAJOR-1: Resolution regresses against the base on real cylinder sections; "resolves at every size" holds only at the origin.**
- Where: `crates/geom/src/curves/conic.rs` `readback_length` (≈1624), `crates/geom-brep/src/carrier_resolution.rs:52,67-81`.
- The read-back charge is `8u·|P|·speed_hi/speed_lo`. `|P|` is the distance from the WORLD origin, so it is larger than the base's semi-axis term once `|P| > 8·speed_lo` (8 radii for a cylinder section).
- The `2τ` reach also doubles the charge on the second in-box branch. That branch is the anchor's mirror at `t ≈ −2θ₀ ≈ −2.53`.
- DEMONSTRATED (`resol.rs`, `resol2-{base,head}.txt`): real `plane_cylinder_section`, r = 1, plane x + tilt·z = 0.3, ε = 1e-9, K = 10 (ρ threshold 1e-10), point = an exact section point at the reach's level, both branches.

| part at x0 | tilt | base ρ (both branches) | head ρ: anchor branch / mirror branch |
|---|---|---|---|
| 0 | 1e-4 | 7.2e-11 resolved | 1.0e-11 / **1.5e-10 UNRESOLVED** |
| 10 | 1e-4 | 7.2e-11 resolved | **1.06e-10 / 2.4e-10, both UNRESOLVED** |
| 100 | 1e-3 | 7.2e-12 resolved | 1.0e-10 / **1.1e-10 UNRESOLVED** |
| 1000 | 1e-3 | 7.2e-12 resolved | **9.9e-10 / 1.0e-9, both UNRESOLVED** |
| 0 | 1e-5, 1e-6 | unresolved | still unresolved (1.0e-10, 1.0e-9) |

- Net effect: no pose in the sweep moves from unresolved to resolved, and several move from resolved to unresolved. A section's end pin at such a pose becomes a kernel limitation where the base read it as the input's.
- The head's actual misses at those points are tiny (0 to 2e-11, column `miss`). The regression is in the charge, not the geometry.
- It contradicts `carrier_resolution`'s module doc: "Read so, the resolution is the same wherever the part sits."
- `section_end_rows::far_held` (`crates/topo/src/chord_join/section_end_rows.rs:60`) passes only because its anchor is exactly `Point3::origin()`, so `|P(mid)| = 0`.
  - By formula: with that arc 1 m from the origin, x = 1e6 gives ρ = 9e-10 (unresolved); at x = 1e4 it is unresolved past |P| ≈ 11 m.
  - `far_held` is also not "the same arc" as `far_centre`. Its centre is (−0.9x, −0.43), not (−x, 0), and at the origin its arc runs nearly along x where `far_centre`'s runs along y.
- No suite row puts a tilted cylinder section off the origin under the resolution gate, which is why CI is green.
- Confidence: sure (measured on both trees).

**MAJOR-2: `Position::squared_distance` jets under-cover at general phases, the value itself included.**
- Where: `crates/geom/src/curves/conic/polynomial.rs:179-236` (turn) and `jet_at` (459).
- DEMONSTRATED (`eval.rs` with JETS=1, `jets_oracle.py`): 2,304 arc-held ellipses (b/a ∈ {0.37, 1e-3, 2.7}; a from 1 to 1e6; |A| up to 4.6e10; 12 phases), against a 50-digit oracle of the stored numbers (v as `plane_basis().1`, which `Position` also uses).
  - 463 of 322,560 jet entries miss their bound, all at b/a = 1e-3, by up to 1.54×.
  - At θ₀ ≈ ±π/2, F itself misses by up to 1.23× (t ≈ ±3.17, the far minor vertex). F′ and F‴ miss by up to 1.53×.
  - At θ₀ = 0 only F″ misses (1.5×, t = 1.6, |A| = 4e3). The bits probe shows those values are bit-identical to the base and the base's bounds are no larger, so that part is the base's.
- The value-level misses at ±π/2 do not occur at θ₀ = 0 for the same anomaly: I added t = ±3.17 and ±0.029 at phase 0 and saw none.
- "An under-bound here reads an extreme as decided when it is not." Height jets hold (worst 0.92 of the bound).
- Confidence: likely. Cause not isolated; part of it is the base's.

**MINOR-1: "nothing cancels beside the anchor at any phase" is false at the anchor's mirror, and the PR's 0.55–0.78 table is pose-specific.**
- Where: `conic.rs` module doc and `offsets` (≈716).
- `−(c₀·2sin²(t/2) + s₀·sin t)` cancels where `cos(θ₀+t) = cos θ₀`, i.e. t = −2θ₀, the second in-box branch of every cylinder section.
- DEMONSTRATED (`eval_oracle.py`): within |t| ≤ 0.9, the miss / u·(|p| + |p−A|) is
  - 1.89 at b/a = 0.37 (θ₀ 0.45, |A| 0.7) and 1.99 at b/a = 2.7, against the PR's 0.78;
  - **372** at b/a = 1e-3 (θ₀ 0.45, t −0.9) and 273 at θ₀ −0.3.
- In absolute terms these stay ≤ 0.4 u·a, inside the resolution's `2τ` reach term. The doc and PR wording should be corrected; the soundness is fine.
- Confidence: sure.

**MINOR-2: The Interval anchor is u·r/|c| wide where the hold engages; "no division by the tilt" is true of ξ, not of the step.**
- Where: `crates/geom-brep/src/intersect.rs` `tilted_section_anchor`, the line `let s = r * wn * excess / c;`.
- DEMONSTRATED (`cyl.rs`, r = 1, ξ beside ±1): the anchor is 1e-14 wide inside the hold, but held it is
  - 5e-12 wide at c = 1e-3, 4.7e-10 at c = 1e-5, 4.5e-8 at c = 1e-7;
  - with the pivot past the section (ξ = 1.3 / −2) at c = 1e-7: 1.0e-2 and 3.3e-2 m.
- The enclosures are sound (0 midpoints off a surface by more than the width). The base's far centre was comparably wide (u·r/c² by estimate, not run), so this is not a regression. It does contradict "held at every tilt, the same at every size" for the Interval lane.
- The filed issue `an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md` names only the frame's 1e-14 and misses this.
- Confidence: sure.

**MINOR-3: The new BUILDS rows sit on the last bit, and the mirror is position-dependent.**
- Where: `crates/sweep/tests/section_end_poses.rs` `BUILDS`.
- DEMONSTRATED (`sweep_builds_probe.rs`): at ε 1e-9 and at ε 1e-12, `d` builds and `d − ulp` builds, but `d + ulp` and `d·(1+1e-12)` refuse `Reduce(SliverSection)`.
  - Every perturbation is still inside the zero band by ~5e-16 / 5e-17, so "builds" is decided by a different gate one ulp away.
- The mirror `−d` (same vertex distance) refuses `OnPlane` at x0 ∈ {0, 1, 30}, but `SectionUnresolved` (the kernel's) at x0 = 900 and −500 (ε 1e-12). That is MAJOR-1's |P| dependence reaching a verdict.
- The +d pose also refuses `SliverVertex` at z0 = 7.
- "Reads the same wherever the part sits" tests only +d, one pose at ε 1e-9 (x0 = 900 alone). It cannot catch any of this.
- Confidence: sure.

**MINOR-4: `READBACK_ROUNDINGS = 8` is a fitted charge that a re-posing would remove.**
- Where: `carrier_resolution.rs:52`.
- It is fitted to "1.3 measured × 4"; the "Float rounding" contract asks to re-pose, not charge. Carrying an end vertex's parameter instead of re-reading it from rounded world coordinates removes the `u·|P|·aspect` term entirely.
- The term is load-bearing. DEMONSTRATED: read-back misses reach 0.31 of the full ρ, but 1123× ρ without the term (far anchors, `eval-read`).
- Its tsv row (`carrier_resolution.rs prod 1 far-centre`) predates it, and "far-centre" does not describe it: it charges arc-held carriers too.
- There is no scheduled exit for the arc-held read-back charge. The filed issue covers only the centre-held gap.
- Confidence: likely.

**NOTE-1: Vertex-anchored polynomial bounds moved, undisclosed.**
- DEMONSTRATED (`bits.rs`, base vs head, 121,536 lines): on circles and centre-held ellipses everything is bit-identical, including re-seams, `quarter_turned_where` and `restatements`.
- On vertex-anchored ellipses the evaluator, derivatives, `azimuth`, speeds and `param_in` are identical, with no signed-zero difference at all.
- But every `ConicPoly` bound grows, through `exact(1)·x` products charged a rounding:
  - jet error up to 2.33× at the anchor, `noise` +19%, `split_second`'s x 1.8×;
  - `range_over`, `sup` and `range_over_turn` move in their last digits;
  - the running point's error grows up to 1.13×.
- The PR says only the running point's bound and the resolution move. Every cone section's zero-lane reading moves.
- Confidence: sure.

**NOTE-2: Two reaches give two statements of one locus.**
- Where: `injective.rs:11281` `one_stated_conic`, `one_conic_read` at 11219.
- `same_content` is "never one locus" by its doc, so two copies of one cut minted at two reaches read as two conics, and `one_conic`'s lift fallback compares derived centres.
- On the base the cylinder section was reach-independent.
- UNTESTED. Confidence: unsure whether any production path mints one cut twice.

**NOTE-3: `pcurve_cache` focal image at a general phase is unexercised.**
- `pcurve_cache.rs:12756-12766` sets `t0: frame.phase` (−θ₀) and turns (va, vb) by θ₀.
- Cone sections are minted at θ₀ = 0, so no row exercises a general phase there.
- BY-INSPECTION, unsure.

## Claims
1. HOLDS. Bit-identical across the sweep (sizes 1e-2 to 1e9, far centres, tilted frames, 13 t values) for evaluator, derivatives, azimuth, Position and every ConicPoly bound probed, semi_diameters against semi_axis_vectors, re-seams, quarter turns, restatements. The transitional doors' Centre arms are identities (by inspection). Resolution is identical by formula (`+ u·8·0`) and resol2-base matched.
2. PARTLY FALLS. The evaluator and derivatives are bit-identical with no signed-zero difference. Polynomial bounds also move (NOTE-1). The resolution moves to `u·(32(2τa+b)+aτ)`. No signed zero differed, so none reaches a decision in the sweep. `of_unit_pair` gives `atan2(−0, 1) = −0`, by inspection.
3. HOLDS / FALLS.
   - The running point bound is sound everywhere: worst 0.895, whole turn, wrap included, b/a down to 1e-3, |A| to 4.6e10.
   - Read-back is within ρ everywhere (worst 0.31).
   - Derivatives are within 7.9 u·a.
   - The "nothing cancels" table claim FALLS (MINOR-1).
4. HOLDS. Re-seams are identity by code. The half turn keeps P(t) bit for bit and the quarter turn to rounding (the head's own rows, CI). Readers checked:
   - `chord_join::seamed_near` (now a no-op on arc-held; the arc spans across the parameter's wrap through `run_from`);
   - `pcurve_cache` `frame.phase` (NOTE-3);
   - `end_face` through `major_first`;
   - test fixtures `held_arc_rows`, `door_rows`, `seam_rows`, `far_graze_rows` (compile and pass).
   No other production reader of `MajorFrame::phase` was found.
5. FALLS (MAJOR-2) for `squared_distance` jets. HOLDS for `height` (worst 0.92). Every first-degree `(p, q)` reader goes through `Position` or the doors (grep), so none reads the principal frame directly.
6. HOLDS at f64: the anchor's residual is ≤ 2.74 u·(|A|+r) on the wall and ≤ 2.03 on the plane, at tilts 1e-1 to 1e-7 (1e-9 decides parallel), radii 1e-2 to 1e6, both signs, ξ held and past ±1. At Interval the enclosures are sound but widen as u/c (MINOR-2). The edge certificate's limit is untouched: `intersect.rs` is the only certificate-adjacent file in the diff, and no certificate code changed (diff stat). Two reaches: NOTE-2.
7. (a) HOLDS against the oracle (read-back ≤ 0.31 ρ). (b) FALLS: a fitted charge a re-pose would remove (MINOR-4). (c) Listed only under a pre-existing row whose disposition does not fit it.
8. Each moved verdict:
   - far_held FALLS as evidence (MAJOR-1).
   - The BUILDS rows build but sit on the last bit (MINOR-3).
   - "Either refusal" loosening: it still pins "kernel limitation, in its words", but it no longer separates in-band from past. It is honest, and weaker.
   - mesh "pipe cut on a tilt": hash only, by diff; base volume not re-run (UNTESTED).
   - split_section_rings at 4e-12 passes on the head at ε 1e-12. Cause NOT verified; the PR's account is plausible given MINOR-2's frame-enclosure widths.
9. HOLDS:
   - The census at 6 crates (geom, geom-brep, topo, sweep, mesh, step-import): "167 production reads … in 52 files, each at its pin, and 47 frame-mint uses at theirs".
   - All `scripts/gates/*.sh`: 0 failures. `work.py lint` ok.
   - The doors `principal_anomaly`, `running_principal_anomaly` and `harmonic_in_parameter` are NOT in `clippy.toml`. Today every caller also reads `frame()` (counted). But `point_at(0) − U·a·c₀ − V·b·s₀` from `principal_anomaly(0)` + `plane_basis` + `semi_axes` derives the centre uncounted (Style S3).
10. See Mutants.

## Style (Q1, Q2, Q3, Q5, Q6, Q7 exercised; Q8 partial: conic.rs's diff read in full, not the whole file)
- S1, Q1 (sure): one rotation by θ₀ is spelled five times.
  - `Conic for Ellipse::semi_diameters` (`u*c0+v*s0, v*c0−u*s0`);
  - `Position::turned`;
  - `squared_distance`'s Rounded copy;
  - `harmonic_in_parameter`'s fold;
  - `anomaly` / `running_principal_anomaly`.
  `Position` re-derives what `semi_diameters` states rather than reading it. `pose.rs frame_gap`'s local `principal` closure re-spells the removed `semi_axis_vectors`.
- S2, Q1 (likely): the major-first rule `semi_v − semi_u` is written twice (`major_frame`, `major_first`). `MajorFrame::phase` and `major_first` are two readings of one selection.
- S3, Q6 (sure): the transitional doors carry "they leave with Conic::frame". No `work/` row names them, the frame's row (`one-stored-form-waits-…`) does not list them, and they are ungated. That makes them a second permanent home for the centre form, unscheduled.
- S4, Q3 (sure):
  - `far_held` cannot go red on placement (anchor at the origin).
  - "Wherever the part sits" at ε 1e-9 has one x0 and only +d.
  - `a_point_beside_the_anchor…` uses |t| ≤ 3.3e-10, so the mirror cancellation is outside its premise.
- S5, Q5 (sure): `carrier_resolution` module doc "the same wherever the part sits" is now false.
- S6, Q2 (likely): `tilted_section_anchor`'s doc runs to 20 lines, longer than the code. "With no division by the tilt" is contradicted three lines later by `/ c`.
- S7, Q7 (unsure): carrying the read-back in world coordinates, then charging for it, is the inversion the README warns about. I would have carried the vertex parameter.

## Mutants
Script: `probes/mutants.sh`. Logs: `mut-*.log`, summary `mutants.txt`.
- reseam (remove `seamed_toward`'s arc-held early return): KILLED by 4 (`a_re_seam_keeps_parameter_zero_at_the_anchor`, `a_re_seam_stores_what_a_half_turn_written_out_stores`, 2 door_rows).
- **turned (`Position::turned` Arc arm → `(x, y)`, i.e. `along`/`height` unturned): SURVIVED all 716 geom rows.**
  - Downstream is UNTESTED: `cargo nextest run --no-fail-fast -p geom-brep -p topo -p sweep` with `polynomial.rs`'s Arc arm in `turned` replaced by `Held::Arc { .. } => (x, y),`.
  - geom has no row on `height`/`along` at a general phase. Brief claim 5's coverage FALLS here. Confidence: sure for geom.
- offsets (plain `offsets` second component `− s0·d` → `+`, `conic.rs:700`), on a narrow filter `-p geom -E 'test(conic)|test(anchored)|test(held_arc)|test(cover)'`: KILLED by 2.
- reach (`summand_reach` Arc → `two`), with `-p geom-brep -p topo -E 'test(carrier_resolution)|test(section_end_rows)|test(anchored)'`: KILLED by 1 (`an_unresolved_carriers_pin_is_a_kernel_limitation`, the origin-anchored fixture of MAJOR-1).
- **readback (`readback_length` → 0), same filter: SURVIVED.**
  - The PR says `sweep::section_end_poses` found the term. UNTESTED there: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all -E 'test(section_end_poses)'` with `conic.rs` `p.norm() * self.speed_hi() / self.speed_lo()` → `T::zero() * p.norm()`.
  - No geom-brep or topo row pins it.
- hold (`held = one`), with `-p geom-brep -E 'test(carrier_resolution)|test(intersect)|test(section)'`: KILLED by 1 (`interval::tilted_ellipse_residuals_enclose_zero_at_interval`). No f64 row sees it.
- step (`s = 0`), same filter: KILLED by 5 (`the_resolution_bounds_each_section_tables_carrier`, `a_plane_cuts_a_cylinder_over_the_region_alone`, `tilted_ellipse_residuals_enclose_zero_at_interval`, `plane_cylinder_axis_angle_trios`, `plane_cylinder_tilted_is_the_exact_ellipse`). The run was stopped at 427/428; the last row was the slow Morse-count row.

## Ran
- bits sweep, base vs head: 121,536 lines.
- Evaluator oracle: 230,400 samples. Jets: 322,560.
- Cylinder mint: 13,500 calls (f64 and Interval).
- resol probe on base and head.
- Sweep perturbation probe at ε 1e-9 and 1e-12, with the PR's section_end_poses and split_section_rings rows.
- `nextest -p geom`: 716 passed.
- Clippy census; all gates.

At ε 1e-12, `a_section_end_at_the_band_edge…_at_the_split…` fails locally on row `t 1e-12, d 1e-9` (`carrier_on_surface_1`). The PR lists it as a base red.

Not checked:
- hosted CI for 4f1cd433 (not looked up: the verdict does not rest on green);
- mesh volume on the base;
- the cause of the split_section_rings widening;
- Interval jets.

I did not read the other lane's branch or any review comment.

Brief corrections:
- Claim 6's "no division by the tilt" holds for ξ only.
- Claim 8's "far section held at θ₀ = 0.45 is now the gate's own refusal" holds only because the anchor is at the origin.
