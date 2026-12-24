# Review A of PR 10193

## 1. Verdict
**APPROVE-WITH-FIXES.** The form is right in ℝ, f64 keeps the digits claimed, and every interval read holds the code's own real. No MAJOR. The fixes are one semantic point that needs a deliberate decision (F1), three test gaps shown by surviving mutants (F3–F5), and doc claims that are not true as worded (F2, F6, F7).

## 2. Findings
**F1 MINOR (design-level). DEMONSTRATED; sure on the numbers, likely on severity.** On a rim δ off its sphere, the near and far forms read different reals, and the near interval excludes the far real and the volume of the solid the stored surfaces bound. In ℝ, near = far + R·e·(A⃗ − A⃗_p), about 2δ·Area·cosθ. Thin cap closed by its disc, rim grown 5e-10 (inside the 1e-9 band), R 50, h/R 1e-6: near form +5.236e-12 = (2/3)δA (1.33e-5 of the cap's volume), far form −3.9e-17, code interval [5.236e-12, 5.236e-12] excludes 0. Same at R 50 h/R 1e-3 and R 10 h/R 0.04 and 0.06. On records on their sphere only to rounding, 45 of 390 near intervals exclude the far real (gap 2uR·Area). So the select (`curved.rs:4541-4563`) "decides nothing" (`:4573-4574`) only for a boundary on the sphere; the volume steps by (2/3)δA across the threshold. Matches `.plane` in kind; disclosed. Not honest: "read as stored, the interval missed the independent reference". That oracle projects too (`sphere_face_mpmath.py:205-219`), and `a_rim_stood_off_its_sphere_moves_no_shape_term` (`:398-435`) pins only that K is invariant under the projection.

**F2 MINOR. DEMONSTRATED, sure.** The three area premises still read `solid_angle(center, …)`, and the meter `R²·Ω/min(P/2, R)` (`curved.rs:4930-4946`) levers its Gauss–Bonnet noise (~u·L/ρ past `FAN_AGREEMENT_SR = 1e-12`) by R/(P/2). Results:
- D-shape 1e-6 m, R 1, at 600 m: true Ω 7.93e-14, f64 −5.6e-9, refused as definite (true width 8.1e-8 m).
- The same at 1e5 m: admitted on +8.8e-6, 1e8× too large.
- D-shape 1e-2 m, R 1e4, at 600 m: refused as definite.
- 4-arc patch ρ 1e-6, R 1e3, 1–20 m out: 12–23 of 40 refused as definite, and Interval escalates all 40.

Not an admissions regression (new margin ≥ old). But "a hole is read by its width" and the rider comment (`a_closed_rider_lying_in_a_face.rs:387-395`) hold only near R ≈ L ≈ 1. It wants a row and a *Not yet*.

**F3 MINOR (test gap). DEMONSTRATED, sure.** The gap triangles of `sphere_curvature` (`:4664-4673`, the `[closed]` term) are pinned by nothing: replacing them with a no-op keeps 127 rows green, since every fixture states its vertices at the arc ends. Code right under jitter (3e-10 on half of 390 faces).

**F4 MINOR (test gap). DEMONSTRATED, sure.** The near/far threshold is not straddled, though `:233-237` says caps 0.04, 0.06 and 0.9 lie "either side". The reaches are 0.78R and 0.95R, both near; the flip is near h/R 0.067. Mutants that survive: threshold R → 2R, and `run` dropped from `reach` (`:4585`). Red: threshold 0.5R, always-near, always-far. No fixture has a reach in (R, 2R), where `across.max(1)` (`:4705`) bites.

**F5 MINOR (test gap). DEMONSTRATED, sure.** `.min(radius)` in `region_width_side` (`:4937`) is unpinned, and the lune-between-meridians case has no row.

**F6 NOTE. DEMONSTRATED.** "Each term of the fourth order" is false for `segment_curvature`'s three terms (`:4728-4734`): each is ~k²Δ³, and they cancel to fifth order (k 0.5, Δ 1e-6: 5.2e-20, 1.0e-20, −6.2e-20, sum 3.5e-33). The budget survives; the wording and C2's "no term cancels against lower order" do not. "No series" is loose (`Real::less_sin`).

**F7 NOTE.** The oracle is independent of the K closed form, not of the derivation. It copies S = R³K − d·A·e, the projection and `near` (`:171-183`), and picks its 4π branch from the code's area (`:197`). It handles ALONG only (reversed faces −2 relative), and its fan assert (`:208`) fails on a thin jittered lune.

**F8 NOTE.** The dispatch's "two cylinder tolerances" do not exist: the change is an import plus `fixture_at(Embed)` → `read_brackets`.

**F9 NOTE, likely.** The rows called cured are still open. The P1 row's "at every ε" is met in part: the 1e-12 thin caps are dropped (pcurve refusal, no row), and heights 5e-5 and 2e-5 at R 1 are gone.

**F10 NOTE, unsure.** `review_r1_rational_probes::probe_sphere_octant` failed once at 1e-12. It has a main-red row and does not reach the change. Not rerun at base.

Style:
- S1 `solid_angle` and `sphere_curvature` are two fans over the same thirds, closing gaps differently (matters most).
- S2 `region_width_side` is `mean_width_side` plus a min.
- S3 the docs argue F1's choice at length.
- S4 "both forms read alike at this threshold" is enforced by nothing.
- S5 the stood-off row compares the near form with itself.
- S6 the references come from an oracle that follows the code's branch.
- S7 `.shape` asks for a row and *Not yet* for the wide form and premises.
- S8 `sphere_offset` is read for the stored anchor but used with the moved anchor in `carried_closed_form`.
- S9 the thin-cap 1e-12 skip has no row.
- S10 three shapes of "read the datum before the carry" in topo.
- S11 both forms are computed and one discarded.
- S12 the module header reads as three conventions.

## 3. Claims
- C1 held: 390 probe faces against an independent 60-digit quadrature (lunes, 3/4/7-gons, caps to h/R 1e-10, D-shapes, two-hole pentagons, reversed, pole on and off, jitter, R 1 to 1e4, at home and at 600 m and 1e5 m).
- C2 broken as worded, held in effect (F6).
- C3 held for the code's real, see F1.
- C4 held (reading plus the BigInt row).
- C5 conforms in kind, two reals (F1).
- C6 held (mutant d from the carried record goes red).
- C7 held on admissions, qualified (F2, F5).
- C8 held.
- C9 partly broken: 13 of 17 mutants red; survivors are the gap triangles, threshold 2R, `run` dropped, `.min(radius)`.
- C10 held: the four reds at the same lines at the merge base.
- C11 partly broken (F1, F4, F6, F7, F9).

## 4. Rubric
Idiom 3; test quality 3; doc honesty 3.

## 5. Executed
PR rows at three ε; geom-brep `sphere cert1` (127) at three ε; the 390-face dump with own reference; the 60-digit port over 800 faces; grown-rim solids; the premise-noise sweep; the PR oracle; 17 mutants plus 2 in sweep; base checkout for the named reds. Not run: full suites, clippy, gates, bare main. Silent deviations: cured rows left open, F2, F9, F8.
