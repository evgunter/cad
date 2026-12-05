---
id: a-sphere-or-torus-face-a-spline-section-bounds-meshes
kind: unit
title: A sphere or torus face bounded by a spline section's projected image meshes, and the joined teapot with it; measured first, then built
status: closed
opened: 2026-12-02
priority: P0
cost: H
branch: tesslane/projected-spline-trims
closed: 2026-12-05
pr: 8033
---


The unit that answers two P0 rows, the two halves of one stop: `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm` (its sphere half) and `a-torus-face-bounded-by-a-projected-spline-image-has-no-chord-bound`. Both were re-banded P0 on 2026-11-25 as stops of `splice/curved-demo-joins-build`: the teapot's handle union builds and the joined pot does not mesh.

## The defect

A section between two quadrics in a general pose is a fitted spline (a periodic cubic since PR 7052). On the face of each quadric its image is a `Pcurve::Projected`. `mesh::chords::chart_image` refuses such an image on every trimmed analytic arm (`UnsupportedCurve`: "the trimmed lane bounds the UV speed of a conic's image only"), so a sphere, torus or cone face that a spline section bounds builds and does not mesh. It is the first stop of every cylinder × sphere, sphere × torus and cylinder × torus boolean in a general pose (`crates/mesh/tests/quadric_pair_sections.rs`), and of the tour's teapot (`demos/tour/src/teapot.rs`, wall 2; `teapot/teapotvessel` on the tess-budget sweep at δ 2e-4).

What is known about the next stop: `geom_brep::Pcurve::speed_bound` already answers a projected net's speed on every analytic chart, safe-side, and on the one sphere image measured it is eleven orders loose (1.4e12 where the image moves at 21: `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`), so lifting the refusal alone turns it into a refusal at the chord budget. What sets the lever near zero there is unmeasured. Past the chord pass, the sphere arm admits faces bounded by circles only (`trimmed::takes_sphere_arm`) and has never walked a projected net; the torus arm is unread for this.

## Unit (2026-12-02, TESSLANE)

**Letter H. Tier: dual review.** It admits a new kind of boundary on two arms of the chart lane, it most likely changes a certified bound in `geom-brep` that the chord rule reads on every chart, and whether the bodies then mesh at a sane density has no oracle but measurement.

Branch `tesslane/projected-spline-trims`, cut from main at `cff2be1fe6`. Two pull requests of this track are in flight in the same files and are NOT under it: PR 7573 (`tesslane/join-split`: the join's split, a coincident-end floor in `chords.rs`, a fold cure in `trimmed.rs`) and PR 7615 (`tesslane/certificate-decides`: every chart-lane face sizes at δ and a triangle its certificate refuses adds a point). Stage 1 does not need them. Stage 2 merges whichever has landed and says what moved.

### Owed, in two stages

**Stage 1: measure, then stop and report.** Build only what measuring needs, behind a switch that does not ship.

- **The corpus.** The bodies of `quadric_pair_sections.rs` (cylinder × sphere in the measured pose and three more, sphere × torus, a rod through a donut, every op that builds), the sphere face of `reach_probes::a_sphere_face_bounded_by_a_spline_section_refuses_in_the_chord_pass`, the teapot's joined vessel and handle as the tour builds them, and poses of your own that put the section near a pole, across a seam, and tangent to a chart line; δ 2e-2 to 2e-4; ε 1e-9, 1e-6 and 1e-12.
- **With the refusal lifted, where does each face stop next**, by cause and count: the chord budget (with the speed bound's value against a sampled speed of the image, per chart), the arm's admission, the walk, a certificate, a fold.
- **The speed bound.** What makes `projected_speeds`' lever collapse on these images (the control hull reaching the axis; a weight's derivative; the span's box), on the sphere and on the torus (which has two angles and no pole). Candidates for a bound that is still certified and within a small factor of the sampled speed, each measured for looseness and cost: a tighter lever over the span's own sub-box; subdividing the span until the bound stops improving; the image's speed read from the surface's own chart map at the carrier's certified box. These are the orchestrator's list, not the edge of the search. No candidate may read ε to choose a chord count, and none may trade a certified bound for a sampled one (`docs/DESIGN.md` `[tolerance.chordal]`, `[loud-failure]`).
- **Past the chord pass**: what the sphere arm and the torus arm need to take such a face (admission, the polygon's walk at a projected net, the pole and seam rules), measured by forcing a sane chord count behind the switch and reading what meshes: triangle counts against the rectangle lane's on a comparable face, worst certificate, folds.
- **The cone half is not this unit's** unless the same change takes it for free; say what it does there.
- **Report**: the tables; which cure you would build and why; what it would change in `geom-brep` and who else reads it (every caller of `Pcurve::speed_bound`); what stays refused, typed, and why.

**Stage 2: build what the orchestrator rules**, with rows that pin relations (a chord count within a stated factor of what the sampled speed needs; the bodies meshing closed, wound and within δ by a sampled distance, at three ε), mutants, the class sweep of `docs/prompts/implementer-discipline.md`, patch digests showing no face without a projected-spline boundary moves, and the tour's wall 2 un-pinned if the joined pot meshes. A change to a ratified page is proposed to Ev as its own `[ev]` pull request, not edited here.

**Pre-push for stage 2**, on the tree pushed, after the last commit: fmt and the benches'; `scripts/run-gates.sh`; `python3 scripts/work.py lint`; the lint job's clippy step (`cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`) and the viewer's; `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`; `geom-brep`'s suite; `mesh` whole with the slow set (`--ignore-default-filter --run-ignored all`) at the three ε; `sweep`'s meshing modules; the tour and the three tools roots; the tess-budget sweep against its baseline; a test costing 0.25 s or more goes in the slow set.

## Corrected (2026-12-02, after stage 1's measurement)

This file said the sphere arm "admits faces bounded by circles only (`trimmed::takes_sphere_arm`) and has never walked a projected net; the torus arm is unread for this", and its rows cite `trim_frontier`, `has_trim_carrier` and `chords::sphere_image`. None of those four names is in the tree, and the claim was not measured: with a sane chord count every sphere, torus and cone face of the corpus meshes with no change to the trimmed lane. The one gate was `chords::chart_image`. It also said lifting the refusal alone "turns it into a refusal at the chord budget": that held only where the loop's control box straddles the chart axis (a torus refused `UnsupportedCurve`, a whole loop on a sphere `ThroughPole`), and elsewhere the face already meshed on the old bound. The unit is therefore a change to one bound and one gate, not an arm of the lane.

## Built (2026-12-02, branch `tesslane/projected-spline-trims`)

- `geom_brep`'s `speed::projected_speeds` reads a net span by span (`net_stretches`): each overlapped knot span's own `sup|C′|` (`geom::NurbsCurve3::span_speed_upper_bounds`) over the lever of its own `p + 1` controls' box, in `Interval`, the largest over the spans. Lever form alone, by ruling; the chart-map form is `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed`.
- `mesh::chords::chart_image` admits a spline's projected image. A line's stays refused. Nothing in `trimmed.rs`.
- Refusals keep their types. No body the kernel builds reaches the remaining `ThroughSingularSet` for a net (`a-coarse-spline-round-a-chart-axis-has-no-speed-bound`).
- Meshes closed, wound and within δ at δ 2e-2, 5e-3, 1e-3, 2e-4, ε 1e-9: cylinder × ball at four poses, ball × donut, donut × rod, a thin rod by and round a ball's pole, cone × rod, cone × ball, and the teapot's joined pot (256 / 484 / 1838 / 8000 triangles).
- Still refuses: a rod's wall 1e-4 m from a ball's pole, the unions at δ 2e-2, and 1e-6 m at δ 2e-2 and 5e-3 (`FoldedTriangle`, a triangle of boundary points only); on a scratch merge of PR 7573 the 1e-4 cell meshes (1006 triangles), so it waits on that PR.
- The cone half: a cone face bounded by a spline section's projected image meshes (cone × rod, cone × ball). A cone face bounded by a conic section is not this unit's and is untouched.

## 2026-12-04 — the fix pass of PR 8033: the lever is read off the net restricted to each part

After review the bound's lever is read off the box of the net RESTRICTED to each part of the asked span (cut at the net's knots and the image's own piece breaks, `projected::piece_controls` at `Interval`), in place of a knot span's `p + 1` controls' box; the speed is still each knot span's own. On fitted sections it is never above the window's bound (0.991 to 1.000 of it over 50 section half-edges) and no triangle count moved. The stage-1 ruling that a coarse net is only filed is superseded: a one-span rational quarter of a parallel, which an imported body can carry, read `ThroughPole` on the equator under the window, and answers under the restriction (`a-coarse-spline-round-a-chart-axis-has-no-speed-bound`, closed with it). Also from review: `geom::NurbsCurve3::span_speed_upper_bounds` reads one pairing of pieces to spans (`geom_core::spline::speed_pieces_by_span`) and has its row in `geom`; the bound's rows are five static witnesses and a search of 120 drawn nets, held against eight mutants; the seven `spline_section_trims` rows no longer stand down off ε 1e-9; a fast row that was red at ε 1e-12 on its line fixture is cured and split in two. With main merged, teapot wall 3's joined pot (the spout's) meshes too, and its mesh pin retired with wall 2's.

## Closed (2026-12-05, PR 8033)

A sphere, torus or cone face bounded by a spline section's projected image meshes, and the teapot's joined pot with it. The bound is `geom_brep`'s `speed::projected_speeds` on a net: each knot span's own speed over the lever of the net restricted to each part of the asked span, a part halved (to depth 20, within a budget of restrictions) while it is wide against a lever its chart reads. It closes the two P0 rows it was dispatched for and `a-projected-spline-images-speed-bound-on-a-sphere-is-eleven-orders-loose`.

What it leaves, each with its own row:

- `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` (P3): the chart-map form of the bound.
- `the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved` (P3): the allowance of 2.0 over a chart's turns is a margin over a measured spread.
- `a-nets-speed-table-is-rebuilt-on-every-ask` (P3).
- `four-section-trim-rows-are-not-run-at-eps-1e-12` (P3): at ε 1e-12 the seven section-trim rows run without their enclosed-volume check.
- `a-thin-rings-equator-arc-taken-as-one-piece-refuses-through-singular-set` (P4) and `subnormal-weights-read-through-singular-set-off-the-axis` (P4).
- The tilted circle near a pole, which this unit's fixtures met and did not cure, is `a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm` (PR 8331).
