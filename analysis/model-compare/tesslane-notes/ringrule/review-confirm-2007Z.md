# Review of PR 8777 at e2cb8fa6a6 (third pass)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. `of_polygon` held against every attack I ran; the fixes are two rows (MINOR 1, 2), because three of its four constants can be wrong with every in-tree row green.

**No test gate has run on this head.** The only check on e2cb8fa6a6 is `merge ref` (run 49373142810), concluded `failure`. So nothing below is "conditional on green": I ran the suites myself (claim 7).

## Corrections to the brief
- Claim 3, "EXACT_FLOOR −484 reds": true, but that is the safe direction (span drawn short). The unsafe direction, −486, is green on all 13 rows (MINOR 2).
- Claim 8: `of_signed_area` is gone from all eight cargo roots, but two `work/` files still name it, and one says a row "now reads" it (Style S7). A doc in `geom-brep` still offers a float shoelace's sign as a winding (Style S8).
- S5's ruling needed no manifest change: `num-bigint` was already a `geom-brep` dev-dependency on main. The PR has no `Cargo.toml` or `Cargo.lock` diff.

## Findings
**MINOR 1 — the loss threshold's size is pinned by no row. DEMONSTRATED, sure.** `polygon_orientation.rs` `of_polygon`, the `4.0 * n * LOSS_PER_POINT` read; `polygon_orientation_rows.rs`.
- `4.0` → `1e-100` (a threshold far under the real loss): 13 of 13 in-tree rows pass. My random probe reads a WRONG SIGN in 0.2 s: CCW where the exact area is clockwise, on
  `[[5.8367871457487436e-248, 5.115783369439569e-287], [1.3918677365156196e-106, 2.2103674871928766e227], [-5.0940762059887816e-172, 5.110383548863945e21], [-2.89672630046046e-74, 6.217550341634604e-60], [-5.136528659811456e-265, 2.759919281423357e97], [2.5216029833055606e-186, -1.5111572745182865e23], [-2.9322353429027657e-117, -7.83313832063466e281]]`.
- `4.0` → `1e100`: 13 of 13 pass. The probe reads none for an area above the doc's bound on
  `[[2.0859248397665138e93, -1.8485190408855855e-273], [-1.0520271803096747e211, 2.4758800785707605e27], [-1.3238366585288233e-72, 8.079938515820432e-305], [-2.1016537458246942e189, -5.65391060729083e73], [-3.925593227096992e-149, 1.142987391282275e-100], [4.000481670964358e307, 287716596231.0], [-1.8788340662190666e109, 3.430964277000937e-222], [-5.915260930833874e-272, 1.320138978415434e-162]]`.
- Cause: every past-span fixture sits hundreds of binades from the threshold (the spike squares about 2³⁸⁰ under it, the 1e-300 square about 2¹⁵⁰⁰ over). `holds` asserts the doc's sentence, but no family lands where it could fail.
- Row to add: both polygons through `holds`, or a family of 1 to 12 points with each coordinate's exponent uniform over −1074..1023 (my family A; about 0.5 % of it reads a lossy none).

**MINOR 2 — `EXACT_FLOOR` is pinned from the safe side only. DEMONSTRATED, sure.** At −486, 13 of 13 rows pass, and so do all 635k cases of my probe. A hand-built witness reads the wrong sign under that mutation: with `t = pow2(-962)` and `e1, e2, e3` the next three floats above 1, `o = [0,0]`,
`[o, [1,0], o, [t*e1,0], [0,t*e3], o, [0,t*e2], [t*e1,0], o, [0,t*e2], [t*e1,0], o, [t,0], [0,t*e2]]`
has twice-area −t²ε² (clockwise, checked in exact rationals). The head reads `None`; at −486 it reads `Some(CounterClockwise)` (residuals 0.75, −0.5, −0.5 of the least subnormal round to 1, 0, 0). Row to add: this polygon asserts `None` with `oracle == Some(Clockwise)`.

**NOTE 1 — the "four times" argument rests on a property the comment does not name. BY-INSPECTION, likely.** `LOSS_PER_POINT`'s comment. "|top| > 4nL, so the loss cannot turn the sum" needs |sum| > |top|/2, which holds for a nonadjacent expansion (Grow-Expansion and Compress under round-to-even) and not for a merely nonoverlapping one (2ᵗ beside −(2ᵗ − 2ᵗ⁻⁵³) sums to 2ᵗ⁻⁵³). Also "one past six times reads its sign" is seven by the comment's own arithmetic (sum − loss > 6nL is needed for top > 4nL). The doc's 8× covers both. The probe found nothing either way.

**NOTE 2 — the planar flip's `None` arm is reachable, and what it does there is right. DEMONSTRATED at the chart level, sure.** `planar.rs` `triangulate_chart`. Probe: random thin triangles, width 0.25 to 8.25 ε, through `chart_frame` then `frame.project` then `of_polygon`, 20 000 per row.
- ε 1e-9: reach 1e8 gives 3865 frames accepted, of which 78 read `None` and 20 `Clockwise`; reach 1e9 gives 18 204 accepted, 1559 `None`, 433 `Clockwise`; reach ≤ 1e6 gives none accepted.
- ε 1e-12: from reach 1e6, 18 303 accepted, 1544 `None`, 463 `Clockwise`.
- Every `None` case went on to refuse `BoundaryBoundsNoRegion` in `triangulate_chart`. Every `Clockwise` case returned `Ok` with one triangle, flipped against the frame's decided normal, as the float sign did before.
- The comment's "at the band's edge" understates where: it is wherever the width is near the coordinates' own spacing (reach·2⁻⁵²), which passes the band from reach ≈ ε·2⁵². I built no body-level witness.

**NOTE 3 — the claim 6 row pins the refusal. DEMONSTRATED, sure.** `trimmed::tests::a_retraced_ring_inside_a_square_refuses_for_its_orientation`.
- `attempt` takes a missing orientation as CCW: red by `index out of bounds` at `tessellate.rs:52` (the fixture's empty `shared`), as the lane said.
- `trim_orientation` skips a no-orientation ring as the planar lane does: red by its own first assertion (`Ok(Some(CounterClockwise))`), with `a_trim_polygon_is_oriented_as_read_and_one_of_no_area_has_none` red beside it.
- Any outcome but `Err(TrimLoopOrientation)` is red. The panic only costs the first mutation its own message; a fixture with real positions would give it one.

**NOTE 4 — claim 7's sentence is false at the function level for one input. BY-INSPECTION, likely.** A chart-lane face holding a zero-area ring: the float sum used to round it to a sign, and about half the time that sign was against the outer loop, so the face meshed. Now it always refuses `TrimLoopOrientation`, while the planar lane meshes the same ring (`a_retraced_ring_meshes_as_its_square`). The gate refuses such bodies per `work/tesslie`, so no finished body should reach it.

## Claims
1. **Held.** Probe: 635k polygons (seven families, each also reversed) against my own big-integer sign. Families: wild exponents; clusters at every scale; two clusters 940 to 985 binades apart; retraced walks exact and an ulp off; rectangles at 2⁻⁶ to 2⁶ of the loss threshold beside a spike with a zero-area stirring walk to 100 points; largest near 2¹⁰²³ with coordinates scaling into the subnormals; subnormal largest with signed zeros and one or two points. No wrong sign, no none inside the span, no none above the doc's bound; the nearest none was within about two binades of it. By inspection: the scaling is exact upward and one rounding downward, the two factors never double-round, product and residual underflow are each within 2⁻¹⁰⁷⁵, `compressed()` and `two_sum` are exact in the subnormals, and one or two points cancel exactly.
2. **Held.** `SCALED_TOP = 500`: the row is `TIMEOUT [30.010s]` with exit 100 under the default profile, and again under `--profile ci --ignore-default-filter`; the other 12 rows pass. The `profile.default` override does reach `ci`.
3. **Held for independence and for going red; falsified for coverage of the bound.** The oracle shares no arithmetic with the read. Re-run: floor −484 reds 2 rows, no loss threshold reds 1, never exact reds 2. My own three mutations (threshold thin, threshold wide, floor −486) are all green: MINOR 1 and 2.
4. **Held.** `git diff --name-status 98ddaa2650 e2cb8fa6a6` is ten files, all this PR's. `.config/nextest.toml` is main's text plus one comment, one filter entry and one override, each naming the existing row. The branch's pre-merge entries for the deleted `faces_that_bound_no_region` rows were dropped, and the file is not resurrected. The new rows go through `mesh::tessellate(&AtRestBody, ..)`.
5. **Held.** Both lanes read the rule before the fill (`planar.rs:470`, `trimmed.rs:615`). The comments match the code; see NOTE 2 for the arm.
6. **Held.** NOTE 3.
7. **Held as run; see NOTE 4.** `--profile ci -p mesh -p geom-brep`: 3410 of 3410. `-p mesh --features budget --profile ci`: 436 of 436. The touched rows (93: planar, trimmed, region, `a_ring_outside_its_face_refuses`, `lift_probes`, `polygon_orientation`) pass at `CAD_TOLERANCE_EPS` 1e-6 and 1e-12; `small_holes…` runs its body at 1e-12 and stands down at 1e-6 as it says.
8. **Held for code, falsified for docs.** `the_tilted_pairs_faces_keep_their_poles_as_sides` asserts what it did, now on the exact sign of the same `[u, sin v]` polygon. See S7 and S8.

## Style
Exercised: Q1 (prose sweep and a constants sweep for `0x7ff`, `<< 52`), Q2, Q3, Q4, Q5, Q6, Q7. Q8 on `polygon_orientation.rs`, its rows file and `planar.rs`'s module doc; **not** `trimmed.rs` end to end.

- **S1 (Q1, sure). The fix mints a second and third `pow2`.** `polygon_orientation.rs` `pow2` is a private copy of `geom_core::pow2` (`real.rs:1351`), whose doc calls itself "The one spelling of an exact power of two", is `const` and reaches the subnormals. `LOSS_PER_POINT` inlines a third `from_bits(.. << 52)`.
- **S2 (Q1, sure). `exponent()` and the two-factor scaling re-spell `step-import/src/recognize.rs:318-329`**: the same "a subnormal's from its leading one" decoder and the same two exact factors, there over `geom_core::pow2`. Neither has a shared home.
- **S3 (Q1, sure). The rows' `parts`/`exact_twice` is the crate's third big-integer f64 decoder**, after `exact_dyadic::Dy::of` and `exact_q::Q::of` in `geom-brep/src` (also `implicit.rs:1367`, `ssi/compensated.rs:423`, `geom-core/src/exact.rs:256`). The oracle stays independent of the read either way.
- **S4 (Q1/Q3, sure). The rows import the read's own `pow2`** for fixtures and for `inside_the_span`, so the span predicate shares a helper with the code it judges.
- **S5 (Q1/Q2, likely). The rule's one home holds `ring == outer` only.** The loop over rings and what a ring with no orientation means are written twice and differ (`planar.rs:470-477` skips it, `trimmed.rs:3003-3008` returns no orientation). `region.rs`'s doc reconciles them in prose ("a loop with none is each lane's own"), which is the comment shape Q2 names.
- **S6 (Q1, sure). "Out and back through the same points" is written three times**: the rows' `retraced`, inline in `tests::a_retraced_loop_reads_no_orientation`, inline in `planar_fill_rows::a_retraced_ring_meshes_as_its_square`. `lift_probes.rs` keeps its float `shoelace` beside the new `orientation` helper (for printed values only).
- **S7 (Q4, sure). Stale `work/` prose.** `work/charttail/a-sweep-row-signs-a-chart-area-by-the-sense-bit-by-hand.md:22` says the mesh row "now reads `PolygonOrientation::of_signed_area(area)`". The symbol is gone; the doc rotted and the code is right.
- **S8 (Q4, likely). A sibling of the defect this PR closes.** `geom-brep/src/props/quad/trimmed.rs:2070` `polygon_winding`: a float shoelace about the chart origin "whose SIGN is the S10 winding", read at `:2362` to sign the result. Not in the diff. Other places to look: `demos/tour/src/uvdump.rs:355`.
- **S9 (Q6, sure). A cited record that is not in the tree.** `planar_fill_rows.rs:96` names `a-ring-nested-in-a-ring-refuses-under-the-chord-words`; no file of that name exists at this commit or at 85fad62c41. A disclosed deviation (wrong words for the nested ring) with no schedule I can find.
- **S10 (Q5, likely). Docs against code.** The module doc says "exact over its points" with no qualifier. `of_polygon`'s doc says "one exact power-of-two scaling" and three sentences later that a scaled coordinate can round; its first sentence gives `None` only for a non-finite coordinate. `planar.rs`'s module doc lists the lane's refusals and never mentions the ring rule.
- **S11 (Q7, likely). Silent fallbacks in a fail-loud tree.** `pow2`'s `unwrap_or(0)` and `exponent`'s `unwrap_or(0)` / `unwrap_or(63)` return a wrong power without a word for an argument out of range. All are unreachable today.
- **S12 (Q2, unsure).** The `SCALED_TOP`, `EXACT_FLOOR` and `LOSS_PER_POINT` comments are longer than the code and carry the whole proof; nothing but MINOR 1 and 2's missing rows would hold them.
- **S13 (Q7, unsure).** An overflowed `Expansion` hangs rather than fails (NaN components, a quadratic walk), and the many-sided row is red only through a timeout. That is `geom-core`'s, older than this PR; `Expansion::is_finite` exists and nothing here reads it.

## Ran / did not run
- **Ran:** everything above, in my own target directories and a side worktree (removed). The tree is clean at e2cb8fa6a6; nothing pushed, no comments, `work/` untouched.
- **Did not run:** a float sum in place of the expansion (the lane's fourth mutation); the slow set beyond the one row; a body-level witness for NOTE 2 or NOTE 4; `trimmed.rs` end to end; `scripts/check-slow-set-names.py` (it wants a listing on stdin; I checked the one added name by hand).
