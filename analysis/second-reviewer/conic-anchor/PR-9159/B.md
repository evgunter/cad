# Reviewer B

REVIEW PR 9159 (conic/anchor) at FROZEN HEAD 4f1cd433. Diff judged: a9c8ce8769...4f1cd433.

**Verdict: NOT-MERGEABLE-AS-IS.** The anchored form itself is sound: the evaluator, the running point and the f64 cylinder mint hold against a 50-digit oracle, and the census and gates are green. But on real plane×cylinder sections the new resolution reads worse than the base's wherever the part is not near the world origin, and on the second in-box branch at any position. So the P1 row's promise ("far-centred sections resolve") holds only at the origin, and verdicts that resolved on the base regress to kernel limitations. Separately, the squared-distance polynomial's jet bounds under-cover at general phases.

Full report, probes, logs and mutant results: branch `<own rows branch>` @ `<sha>`, `analysis/conic/<own probe dir>/` (report.md, README lists each probe).

## Findings

**MAJOR-1: Resolution regresses against the base on real cylinder sections; "resolves at every size" holds only at the origin.**
- Where: `conic.rs` `readback_length` (≈1624), `carrier_resolution.rs:52,67-81`.
- The read-back charge is `8u·|P|·speed_hi/speed_lo`. `|P|` is the distance from the WORLD origin, so it exceeds the base's semi-axis term once `|P| > 8·speed_lo` (8 radii for a cylinder section).
- The `2τ` reach also doubles the charge on the second in-box branch, the anchor's mirror at `t ≈ −2θ₀ ≈ −2.53`.
- DEMONSTRATED (`resol.rs`, `resol2-{base,head}.txt`): real `plane_cylinder_section`, r = 1, plane x + tilt·z = 0.3, ε = 1e-9, K = 10 (threshold 1e-10), exact section points at the reach's level, both branches.
  - x0 = 0, tilt 1e-4: base 7.2e-11 resolved; head 1.0e-11 (anchor branch) / **1.5e-10 UNRESOLVED** (mirror branch).
  - x0 = 10, tilt 1e-4: base resolved; head **1.06e-10 / 2.4e-10, both UNRESOLVED**.
  - x0 = 100, tilt 1e-3: base 7.2e-12; head mirror branch **1.1e-10 UNRESOLVED**.
  - x0 = 1000, tilt 1e-3: base 7.2e-12; head **9.9e-10 / 1.0e-9**.
  - tilt 1e-5 and 1e-6 are unresolved on both trees.
- No pose moves from unresolved to resolved; several move the other way. The head's actual misses are 0 to 2e-11: the regression is in the charge, not the geometry.
- It contradicts the module doc's "the same wherever the part sits."
- `section_end_rows::far_held` (`section_end_rows.rs:60`) passes only because its anchor is exactly the origin (|P| = 0).
  - With that arc 1 m from the origin, x = 1e6 gives ρ = 9e-10 (unresolved); at x = 1e4 it is unresolved past |P| ≈ 11 m.
  - `far_held` is also not "the same arc" as `far_centre`: its centre is (−0.9x, −0.43), and at the origin its arc runs nearly along x where `far_centre`'s runs along y.
- No row puts a tilted section off the origin under the gate, which is why CI is green.
- Confidence: sure.

**MAJOR-2: `Position::squared_distance` jets under-cover at general phases, F itself included.**
- Where: `polynomial.rs:179-236` (turn) and `jet_at` (459).
- DEMONSTRATED (`eval.rs` with JETS=1, `jets_oracle.py`, 50-digit oracle of the stored numbers): 463 of 322,560 jet entries miss their bound, all at b/a = 1e-3, by up to 1.54×.
  - At θ₀ ≈ ±π/2, F misses by up to 1.23× (t ≈ ±3.17, the far minor vertex); F′ and F‴ by up to 1.53×.
  - At θ₀ = 0 only F″ misses (1.5×). Those values are bit-identical to the base and the base's bounds are no larger, so that part is the base's.
  - At phase 0, t = ±3.17 and ±0.029 show no value misses, so the value-level misses at ±π/2 are new with general phases.
- Height jets hold (worst 0.92).
- Confidence: likely. Cause not isolated.

**MINOR-1: "nothing cancels beside the anchor at any phase" is false at the anchor's mirror.**
- `−(c₀·2sin²(t/2) + s₀·sin t)` cancels at t = −2θ₀, which is every cylinder section's second branch.
- DEMONSTRATED: within |t| ≤ 0.9, miss / u·(|p| + |p−A|) is 1.89 at b/a = 0.37 and 1.99 at 2.7 (the PR says 0.78), and **372** at b/a = 1e-3.
- In absolute terms it stays ≤ 0.4 u·a, inside the `2τ` term. The wording is wrong; soundness is fine.
- Confidence: sure.

**MINOR-2: The Interval anchor is u·r/|c| wide where the hold engages.**
- Where: `tilted_section_anchor`, `let s = r*wn*excess/c`. "No division by the tilt" is true of ξ, not of the step.
- DEMONSTRATED (`cyl.rs`, r = 1): 1e-14 wide inside the hold; held, 5e-12 at c = 1e-3, 4.7e-10 at c = 1e-5, 4.5e-8 at c = 1e-7.
- With the pivot past the section (ξ = 1.3 / −2) at c = 1e-7: 1 cm and 3.3 cm.
- The enclosures are sound. The base's centre was comparably wide by estimate, so this is not a regression. The filed Interval issue misses it.
- Confidence: sure.

**MINOR-3: The BUILDS rows sit on the last bit.**
- DEMONSTRATED (`sweep_builds_probe.rs`): at both ε, `d` and `d − ulp` build; `d + ulp` and `d·(1+1e-12)` refuse `Reduce(SliverSection)`, though still inside the band.
- The mirror `−d` refuses `OnPlane` at x0 ∈ {0, 1, 30} but `SectionUnresolved` at x0 = 900 and −500 (ε 1e-12). That is MAJOR-1 reaching a verdict.
- +d refuses `SliverVertex` at z0 = 7.
- "Wherever the part sits" tests only +d, and at ε 1e-9 only x0 = 900.
- Confidence: sure.

**MINOR-4: `READBACK_ROUNDINGS = 8` is a fitted charge a re-posing would remove.**
- Carrying the vertex parameter instead of re-reading it from world coordinates removes the term.
- It is load-bearing: misses reach 0.31 of ρ with it and 1123× ρ without it.
- Its tsv row's "far-centre" disposition predates and misdescribes it. No scheduled exit for the arc-held charge.
- Confidence: likely.

**NOTE-1: Vertex-anchored ConicPoly bounds moved, undisclosed.**
- DEMONSTRATED (`bits.rs`, 121,536 lines base vs head): the evaluator, derivatives, azimuth, speeds and `param_in` are bit-identical with no signed-zero difference.
- Every ConicPoly bound grows: jets up to 2.33×, `noise` +19%, `split_second` 1.8×. The running point's bound grows up to 1.13×.
- Confidence: sure.

**NOTE-2: Reach-dependent anchors.** Two reaches mint two statements of one locus. `one_stated_conic`/`one_conic` (`injective.rs:11219,11281`) then read them as two conics. UNTESTED, unsure.

**NOTE-3:** The `pcurve_cache` FocalImage (`t0: frame.phase`, the turned va/vb, 12756-12766) is exercised only at θ₀ = 0. BY-INSPECTION, unsure.

## Claims
1. HOLDS. Bit-identical on circles and centre-held ellipses (sizes 1e-2 to 1e9, far centres, tilted frames): evaluator, derivatives, azimuth, ConicPoly, semi_diameters, re-seams, quarter turns, restatements. Resolution identical.
2. PARTLY FALLS. Evaluator and derivatives identical with no signed-zero difference; polynomial bounds move (NOTE-1).
3. Running point sound everywhere (worst 0.895); read-back within ρ everywhere (worst 0.31); derivatives within 7.9 u·a. The "nothing cancels" table FALLS (MINOR-1).
4. HOLDS. Re-seams are identity by code, half turn bit for bit, quarter turn to rounding. Readers checked: `chord_join`, `pcurve_cache`, `end_face`, fixtures.
5. FALLS for `squared_distance` (MAJOR-2); HOLDS for `height`. Coverage: the `turned` mutant survives all geom rows.
6. HOLDS at f64: anchor residual ≤ 2.74 u·(|A|+r) on the wall, ≤ 2.03 on the plane, tilts 1e-1 to 1e-7, radii 1e-2 to 1e6, ξ held and past ±1. Interval: MINOR-2.
7. (a) HOLDS. (b) FALLS (MINOR-4). (c) Listed only under an old row whose disposition does not fit it.
8. Moved verdicts:
   - far_held: evidence FALLS (MAJOR-1).
   - BUILDS rows: last-bit (MINOR-3).
   - "Either refusal" loosening: honest, but weaker.
   - mesh hash and split_section_rings cause: UNTESTED (split_section_rings passes at 4e-12).
9. HOLDS:
   - Census over geom, geom-brep, topo, sweep, mesh, step-import: OK (167 reads in 52 files, 47 frame-mints).
   - All gates pass; `work.py lint` ok.
   - The transitional doors are not in `clippy.toml`. `principal_anomaly(0)` + `plane_basis` + `semi_axes` + `point_at(0)` derives the centre uncounted.

## Mutants
- reseam: KILLED by 4.
- **turned (`Position::turned` Arc → `(x, y)`): SURVIVED all 716 geom rows.** Downstream UNTESTED: `cargo nextest run --no-fail-fast -p geom-brep -p topo -p sweep` with that arm replaced.
- offsets (narrow filter `-p geom -E 'test(conic)|test(anchored)|test(held_arc)|test(cover)'`): KILLED by 2.
- reach: KILLED by 1, the origin fixture.
- **readback → 0: SURVIVED** the carrier_resolution / section_end_rows / anchored rows. UNTESTED on sweep: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all -E 'test(section_end_poses)'` with `readback_length`'s Arc arm → `T::zero()*p.norm()`.
- hold (`held = one`): KILLED by 1, the Interval row only.
- step (`s = 0`): KILLED by 5.

## Style (Q1, Q2, Q3, Q5, Q6, Q7; Q8 partial)
- S1 (sure): the θ₀ rotation is spelled five times: `semi_diameters`, `Position::turned`, `squared_distance`'s copy, `harmonic_in_parameter`, `anomaly`/`running_principal_anomaly`. `Position` re-derives what `semi_diameters` states. `pose.rs frame_gap`'s `principal` closure re-spells `semi_axis_vectors`.
- S2 (likely): `semi_v − semi_u` is written twice (`major_frame`, `major_first`).
- S3 (sure): the transitional doors have no work row, are not in the frame row, and are ungated: a second permanent home for the centre form.
- S4 (sure), tests that cannot go red:
  - `far_held` (anchor at the origin);
  - "wherever" covers only +d, one x0 at 1e-9;
  - the anchor row's |t| ≤ 3.3e-10 excludes the mirror.
- S5 (sure): `carrier_resolution`'s module doc "the same wherever the part sits" is now false.
- S6 (likely): `tilted_section_anchor`'s 20-line doc says "no division by the tilt", then the code divides by `c`.
- S7 (unsure): charging the world-coordinate read-back is the inversion the README warns about.

## What I ran
- bits sweep base vs head: 121,536 lines.
- Evaluator oracle: 230,400 samples. Jets: 322,560.
- Cylinder mint: 13,500 calls.
- resol probe on base and head.
- Sweep perturbation probe at ε 1e-9 and 1e-12.
- `nextest -p geom`: 716 passed.
- Clippy census; all gates.

At ε 1e-12 the split band-edge row fails on `t 1e-12 d 1e-9`, which the PR lists as a base red.

Not checked: hosted CI, mesh volume on the base, the split_section_rings cause, Interval jets.

I did not read the other lane's branch or any review comment.

Brief corrections:
- Claim 6's "no division by the tilt" holds for ξ only.
- Claim 8's far_held refusal holds only because the anchor is at the origin.
