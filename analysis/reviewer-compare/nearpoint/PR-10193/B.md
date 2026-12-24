# Review B of PR 10193

## 1. Verdict
**APPROVE-WITH-FIXES.** The mathematics is right, checked in ℝ and against an independent 60-digit reference on 60 new faces plus the PR's 40. Every interval held its reference, and 12 of 15 mutants went red. No MAJOR. Two MINORs on the near/far select, plus doc honesty.

## 2. Findings
**MINOR-1. DEMONSTRATED, sure.** The two forms read different reals on a rim off its sphere, by far more than the δ·Area the PR states. The body and `curved.rs:4564-4566` ("decides nothing") carry no on-sphere qualifier. The far form takes Gauss–Bonnet from the stored circle's plane, and the near form reads the radial projection. For a rim plane shifted δ along its axis, they differ by about (R/2h)·δ·Area. R 50, δ 3e-10, near − far flux per area:
- cap h/R 0.04: 7.45e-9 (25δ);
- cap h/R 0.06: 4.93e-9 (16δ);
- on the sphere: 6.5e-15 and 1.5e-14;
- cap h/R 1e-6: 3.0e-4.

A rim stood off radially gives 2δ·Area. Not unsound (`select_le_zero` hulls at a straddle), but at f64 the measure steps by ~20δ·Area at the threshold.

**MINOR-2. DEMONSTRATED, sure.** The rows said to straddle the threshold (`:231-233`) both read near (measure −0.222 and −0.052); only Belt and Cap(0.9) read far. A one-rim cap's anchor is its rim vertex, so far starts near h/R ≈ 0.055, and "a cap past a sixth of a turn" is wrong. Mutant threshold 1 → 0.9 passes all 62 rows.

**NOTE-1. DEMONSTRATED.** `segment_curvature`'s terms (`:4728`) are each O(k²Δ³) and cancel to O(k²Δ⁵) (k 0.5, Δ 1e-4: 5.2e-14, 1.0e-14, −6.2e-14, sum 3.5e-23), so "each term of that order" is false. `:4593-4595`'s u·s³ overstates. Harm nil.

**NOTE-2. DEMONSTRATED.** The `[closed]` gap triangles (`:4657-4666`) are unpinned: mutant M4c passes every row.

**NOTE-3. DEMONSTRATED, likely.** Large-radius faces refuse their premise at Interval: a 1 m patch with a 1 mm hole on R 200 km refuses `props_sphere_face_area` (margin [−3.45, 4.45]), and a cap h/R 1e-12 on R 1 refuses `props_sphere_loop_area` (±0.04). Not a regression. "A hole is read by its width" holds at f64 only.

**NOTE-4.** The oracle is only partly independent: K by quadrature is, but it reproduces the near/far split and the 4π branch from the code's area (`:196`). Its fan check asserts on a circle off the sphere (crashed on a plane-shifted probe).

**NOTE-5. DEMONSTRATED.** Two unmentioned reds outside the unit: `narrow_review_corner_on_ball_battery` (4 BAD unions, same on base sources), and topo `sphere_twin_rows_interval` under `cargo test` (process-wide K).

**NOTE-6.** Brief corrections: the cylinder "tolerances" are the forced `read_brackets` change; cured rows left open match state-sync practice; the moot row checks out.

Style:
- `region_width_side` is a second `mean_width_side` (matters most).
- Two fans over one boundary, both spelling Van Oosterom–Strackee (matters most).
- `FaceContribution.flux` carries S(a).
- `carried_closed_form` returns `Option<Result>`.
- The EX2 roster omits `SphereOffset`.
- The rows pin their band to the default ε.
- REFERENCES at 4× the miss.
- The thin-cap 1e-12 skip has no row.

## 3. Claims
- C1 held: 60 new faces (strips, leans, spins, chart pole inside and on the rim, vertex gaps, off-centre holes, caps to h/R 1e-12 on 200 km).
- C2 held, docs overstated.
- C3 held: 102 intervals contain the reference; the 7.3e-7 width is a·A⃗.
- C4 held.
- C5 held, docs overstated (MINOR-1).
- C6 held: M6 turns `a_large_ball` red, 2.6e-10 against 3e-14.
- C7 held.
- C8 held.
- C9 mostly held: killed M1, M2, M3a, M3c, M4a, M4b, M4d, M4e, M5, M6, M7, M8; survived M3b (MINOR-2) and M4c (NOTE-2).
- C10 held: four reds reproduce; 105 sweep sphere rows the same at head and base; topo 170 rows at three ε.
- C11 partly.

## 4. Rubric
Idiom 4; test quality 3; doc honesty 3.

## 5. Executed
Builds and runs of four crates at three ε on the touched rows; mpmath identity checks; own reference and probe; 15 mutants; a base-source build. No SILENT deviations found; the thin-cap skip is disclosed but unscheduled.
