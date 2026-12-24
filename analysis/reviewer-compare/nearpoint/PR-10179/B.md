# Review B of PR 10179 at `c384d10530`

## 1. Verdict
**APPROVE-WITH-FIXES.** No MAJOR. The maths holds in ℝ against a reference independent of the PR's oracle, the quadrature bound is sound, and every plausible mutant of the reading itself goes red. Four MINORs: a convention gap between the two ellipse readings, a false bound in `cone_foot`'s contract, the quadrature bound pinned by no test, and stale prose. The PR head has moved to `89f328ce73` (unreviewed). One process listing showed another process's command line (`cargo test -q -p geom-brep --test all -- rev_dump_random --ignored --nocapture`); not used. The broad `cone` filter at 1e-12 was stopped after ~50 minutes.

## 2. Findings
**MINOR-1. The two ellipse readings are two different reals on a steep cone; the PR's own oracle fails on such faces.** DEMONSTRATED, sure. `cone_shape.rs:315-329`, `:336-360`, `:132-137`; `cone_face_mpmath.py:138-146`. `ellipse_far` reads slant as height over `cos α`; `ellipse_near` reads `F⃗·k/sin α`. They agree only if the stored ellipse lies on the stored cone; a placed record stands ~1e-13 off. The switch is chosen by conditioning, so which real is enclosed changes with span. The oracle models only the by-height reading and fails its own containment check on 4 of 780 faces (sector with a cut, placed). Worst: α 0.5, radius 0.3, width 4.5, Cut(−0.4), placed: interval area [2.0193091114889135, 2.0193091114892936]; by-height reference 2.0193091114893877, outside by 9.4e-14; 60-digit `F⃗·k/sin α` 2.0193091114891384, inside; stand-off 1.24e-13. Forced near and forced far never disjoint (0 of 1,278).

**MINOR-2. `Real::cone_foot`'s stated accuracy is false on nearly flat cones.** DEMONSTRATED, sure. `real.rs:962-966`, `exact.rs:626-640`. Real error ~`2⁻¹⁰⁵·(ρ²+h²)/(ρ cos α + |h| sin α)`. Against exact rationals, 4,000 random questions: 1,038 exceed the bound; worst 7.8e8× (α = π/2, ρ 2.4e9, absolute 4.5e-11); with ρ ≤ 1 km, 1.6e3× (absolute 9.4e-25). Holds for α ≤ π/4. Doc/contract defect.

**MINOR-3. The quadrature's certified bound is pinned by no test.** DEMONSTRATED, sure. `cone_shape.rs:415`, `:507-508`. Survive every cone/foot/remainder row: `LEFT_OUT` ×1e-10; `left_out()` on `bend` deleted; `proved` threshold 0.75 → 0.999. `Interval::left_out` → zero is red only in the door's own unit row.

**MINOR-4. The interval area's widening near the apex is not necessary, and the body's reason is not the cause.** DEMONSTRATED, sure. `cone_shape.rs:132-137`, `:167-172`, `:212-219`. Every slant is read past the anchor's, so the anchor's width counts once per edge. With the anchor collapsed to a point (area unchanged in ℝ): half wall α 0.5 4.6e-12 → 8.0e-13; nearly flat 2.4e-12 → 1.3e-14; ellipse cut τ 1e-5 7.3e-10 → 1.8e-12.

**MINOR-5. Stale text.** BY-INSPECTION. `curved.rs:2226`; `docs/GERM-CONE-SECTOR-SPEC.md:302-304`; `props_cone_vector_area.rs:933-935` tolerance `256ε·k·reach/sin α` (likely); `cone_shape.rs:411` "2⁻⁵⁴" off by two; "closed form" names (unsure).

NOTEs: N1 the Interval exact path of `cone_foot` is reached by no cone face (demonstrated: forcing plain turns only the door's own row red); N2 the oracle is the same derivation as the code, and its records have no vertex points; N3 "no area misses by more than 4.4e-15" holds for the 24 records only: far steep cuts read 1.2e-12 at home and 8.6e-11 placed, all enclosures held; N4 the brief's `.bound` does not exist at this head; N5 `per_loop` areas and the side decision still read `axial / sin α` (`curved.rs:2936-2952`), per-loop areas not mentioned; N6 200 of 1,080 extreme-angle probes refused by existing premises, not checked against main.

Style: S1 exact.rs:640-665 copies `axis_foot`'s first twenty lines, and the seven-file door pattern repeats per kind (sure); S2 `LEFT_OUT`'s derivation hard-codes `REACH`'s 4 and `R ≤ 1.6` for `PIECES = 8` (sure); S3 `reach ≤ 1.6` held by a comment; S4 `edges.zip(turns.edges)` positional pairing; S5 the drafted revolve's τ 1e-5 area allowance 1.8e-10 against 1.5e-13; S6 width guards copied by hand, no workflow runs the oracle; S7 the foot row's 8ε slack; S8 both arms of the steep/flat select evaluated; S9 the `(pt, arr)` closure written twice, and the unit tests' `frame()` bypasses `reference()`; S10 `props_cone_vector_area.rs` title.

## 3. Claims
C1 held (1,560 readings against the old exact form; worst flux 6.0e-15, area 1.3e-12). C2 held, with MINOR-1 and MINOR-4 (oracle on 1,660 extra records). C3 partly broken (enclosure sound in 4,000; f64 claim false near π/2). C4 held (proof re-derived; 40-digit check over 160 arcs: worst 4.9e-26 of H·M against 5e-18). C5 held (N5 aside). C6 held by inspection. C7 mostly held: 16 mutants, 12 red, 3 survive (MINOR-3). C8 held as far as run. C9 partly (MINOR-2, MINOR-4's explanation, MINOR-5).

## 4. Rubric
Idiom and structure 4; test quality 3; doc and comment honesty 3.

## 5. Executed
geom-core cone/foot/remainder and `cone_shape` unit rows at three ε; geom-brep `cone` filter (209) at default and 1e-6, 1e-12 unfinished; the four touched files at three ε; sweep witness, bowl, keel and the two named reds. Probes: old-form comparison, oracle on extra records, forced near/far, anchor-as-point, 4,000 `cone_foot` questions, truncation check, 16 mutants. Not run: topo, rest of sweep, mesh, editor-core, clippy, gates, main's build. SILENT deviations: MINOR-1, MINOR-4, N5.
