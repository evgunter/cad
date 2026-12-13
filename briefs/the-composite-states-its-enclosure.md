# Unit brief — the ring composite states a bracket that encloses its root

**Branch** `scalar/the-composite-states-its-enclosure`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/a-spline-crossing-on-a-trim-edge-within-its-reach-refuses.md`, whole, above all "The walk's bracket, measured".
**Ratified text** `crates/geom-core/README.md` DL5.2, as ruled on `[ev]` PR 8145 (2026-12-04): a searched crossing's check encloses the root; a value is proposed only where nothing else will do.
**Precedent** PR 8161: a conic's bisected root and a line's crossing of a spline chart are admitted only inside the bracket their search proved, and their readers get its length. Read its body and diff first; this unit gives the ring composite the same shape. The orchestrator's log (`work/scalar/log.md`, 2026-12-04, "`[ev]` PR 8145 merged") scoped it: the walk states its proved bracket; the lever and `every_candidates`' joined-by-stretch arm go; `spline_face::settle`'s doc and `Unadmitted::Unbounded`'s text follow.

## The difficulty, measured

The composite walk's bracket (`geom_brep::curve_face::composite::walk`) encloses the root of the CERTIFIED FORM (the rounded Bernstein form), not of the residual and not of the model: on a torus 100 × 0.1 at sine 1e-3 the exact root sat about 12 zero-bands outside it, on 100 × 0.01 about 3.3 bands the other side. Stating that bracket as the reach would be unsound. So the bracket the door admits in must enclose the model's root, by one of:

- bounding the form's evaluation rounding and widening the bracket by it, or
- minting the bracket on the metred residual: a sign change of the residual proved at `T` (an enclosure scalar where it certifies) at both ends.

Choose with evidence and say why in the PR body. **Containment is the test, not width**: build rows that check the stored bracket against the root found in exact or high-precision arithmetic on the fixtures above and on a steep crossing, and a mutant that narrows the bracket by one band must go red.

## What moves

With the reach an enclosure of the root, a crossing on a trim edge or vertex reads `OnEdge` / `OnVertex` where it now refuses `Unsettled::Reach` (`topo::contain::placed_within_reach`). Rows that state the refusal today move, each to what it now answers, and the PR body says why that answer is right: `contain::reach_rows::a_shallow_crossings_containment_answers_one_way_or_refuses`, `boolean::planar_lane_carrier_rows::an_arc_crossing_a_face_on_its_trim_edge_refuses_within_its_reach`, `boolean::face_reading_rows::a_spline_crossing_within_its_reach_of_the_trim_refuses`, and SPLICE's `end_rule_rows` named in the row (SPLICE has no orchestrator; note the move in the PR body). Measure how many bodies of the suites (python, demos) answered differently.

## Coupled, and what to report

`work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md` is a reader of this composite's proposal and is held until you report: say in your report exactly what a composite crossing hands its readers after your change (type, what its reach means, how a reader decides for every candidate), so that row can be specified on it. `scalar/a-line-cell-the-closing-cannot-narrow` runs now in `curve_face/line_patch.rs`, beside `cross.rs`; if you change `cross.rs`'s `Along` / `Proposal` types, say so in your PR body.
