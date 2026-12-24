# Review A of PR 10382

## 1. Verdict
**APPROVE-WITH-FIXES.** No correctness defect found. The fixes are small: test-power gaps and doc/row wording. The mean-value derivation in `Interval::axis_foot` held against ~900k exact-reference points, including alone, and every mutant of it went red in the PR's own row.

## 2. Findings
MAJOR: none.

**M1 MINOR. DEMONSTRATED, sure.** No test checks the sign of a junction's turn (`curved.rs:2427-2433`, `closure.rs:343-352`). Mutant T1 (step reversed to `*a − *b`) survives the lib and integration cylinder/`far_walls` rows at default and 1e-12. T3 (wrong step) goes red in 16 rows.

**M2 MINOR. DEMONSTRATED, sure.** Putting the slide back at the walk's own scalar is not caught. S1-f64 (re-slide only in `closed_form_about`) passes both sweep far-rod rows at 1e-12. Only with the `quad_lane` interval arm slid too does `a_rod_tipped_off_the_coordinate_axes…` go red (`parallel_cylinder_join.rs:679`).

**M3 MINOR. BY MEASUREMENT, likely.** The cost disclosure is per face only. Bodies at opt-level 1, best of 40, three runs each:

| | main | head |
|---|---|---|
| `mass_properties`, tipped far rod | 0.045–0.070 ms | 0.16–0.17 ms (~3×) |
| `mass_properties`, drum ∪ rod | 0.09–0.17 ms | 0.15–0.31 ms (~2×) |
| whole `topo::union` | 32.0 / 30.9 / 32.6 ms | 33.3 / 31.7 / 33.5 ms (~+3%) |

Acceptable for the booleans. Cheaper sound paths: take the plain foot first and the exact one only near the band edge, or one exact foot per face with plain feet about it (that costs some margin). The P4 cost row's "only if a body shows it": `mass_properties` does.

NOTEs:
- N1: the `Interval::axis_foot` doc (`interval.rs:913-929`) says past 2^±100 reads plain, but a middle below 2^-100 is snapped to 0 and taken through the derivation. The code is sound; the doc is inexact.
- N2: the new `cylinder_green_conditioning` reference (`:218-243`) uses the same `Expansion::difference_dot` as the code, so it is not independent. 4.47e-15 against 1e-14, and the old assertion still holds (2.92e-13 against 1e-12), so it is a tightening. L1 turns it red.
- N3: two open rows (`work/scalar/a-dual-over-an-enclosure…`, `work/readreach/points-are-chosen-out-of-a-box-values-enclosure`) still cite the slide's door.
- N4: the closed P2 leaves the 7.2e-3 and 1.65e-7 widths with no row (unsure whether owed).
- N5: the corner row samples corners only; interior sampling found nothing.

Style:
- S1: `CircleOffAxis` then `CenterOnAxis` decide the same value in the same band (`:2929-2937`).
- S2: `cylinder_face_about`'s `loops` and `carried` agree by convention.
- S3: second spelling of the empty rule.
- S4: two `about_axis` functions.
- S5: a third reading door is coming with 10189, unscheduled.

## 3. Claims
- C1 held. By inspection: the MVT Jacobian is over the hulls, and `n` falls back to [-1,1]³ when rho holds 0. By execution: 6000 adversarial cases in 8 families (near-axis straddles, |k| to 1e-29 and k boxes holding 0, origins to 1e9, widths to 2×, middles below 2^-100, large cancellation, r ≤ 0), ~150 points each, against exact rationals and 100-digit mpmath. 0 violations in 896,733 points, met and centred-alone; plain uncertified in 5194, where centred stood alone. A middle-derivative mutant gives 22,796 violations; seven interval mutants turn the corner row red.
- C2 held: the oracle extended with 36 poses holds all 99; the f64 miss is identical across origin lifts.
- C3 held: d ≤ 4e-13 reads, 3e-12 escalates, ≥ 5e-11 refuses, both tilts and poses, origin ±1 km and 10 km.
- C4 held: `surface_anchored_at` moved only Plane and Cylinder; topo lib (4889) and all at three ε.
- C5 held (M1).
- C6 held.
- C7 held with caveat (M3).
- C8 mostly held: red for the seven interval mutants, L1, T3, S1 with the interval lane; surviving T1 and S1-f64.
- C9 held: geom-core, geom-brep, topo at three ε clean except main's contact red and one harness row.
- C10 mostly held (N1, N3, N4).

## 4. Rubric
Idiom 4; test quality 4; doc honesty 4.

## 5. Executed
The C1 checker (900k points), seven interval mutants, an off-axis probe, an oracle extension (99 records), width measurements, the old green assertion, per-face and body timings against main, mutants L1/T1/T3/S1, and the suites above. topo at opt-0 after two OOM kills. One timing run linked main's libraries; it was caught, discarded and re-timed. None SILENT.
