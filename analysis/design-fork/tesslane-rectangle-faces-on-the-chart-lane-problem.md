# The problem: what an iso-rectangle face is meshed from

You are a designer. Read `docs/prompts/designer.md` in full first; it binds you. This is the statement of the PROBLEM. The options are yours to find.

## Where to read

A checkout is at `/root/.local/share/cad-work/tesslane-rect` (branch `tesslane/rectangle-measure`, `e84e7056f2a`): main's tree as of PR 7615, plus a measurement seam. Read it; do not edit it, build in it, or push from it. Read no branch under `analysis/`, no pull request's comment thread, and nothing else under `/root/.local/share/cad-work/`. You may run `git log`, `git show` and `rg` there. The seam (`crates/mesh/src/measure.rs` and the two places that consult it) is an instrument and proposes nothing.

- `crates/mesh/README.md` `[mesh.sizing]`: the rule ("as coarse as possible without extra work") and what it says of each lane.
- `work/tesslane/plan.md`, "The chart lane": the final state two designers reached independently on 2026-11-14 (one lane meshes every non-planar face) and its units. Unit 6 is this question.
- `work/tesslane/rectangle-faces-move-to-the-chart-lane.md`: the unit, with its dated notes and its own rule for stopping.
- `crates/mesh/src/tessellate.rs`: `Lane`, `route_of`, `Route`, `Trim`. `crates/mesh/src/curved.rs` and `walk.rs`: the curved lane (the iso-rectangle lane) and its chart-inverse walk; `pole_columns`. `crates/mesh/src/trimmed.rs` and `chart_table.rs`: the chart lane and its table (`AnalyticRow::lattice_rows`, one arm per chart); `repeat_columns`. `crates/mesh/src/chords.rs`: the one chord rule.
- `crates/topo/src/pcurves_rings.rs`: `face_lift_as` and `RingPlacementError::OuterOpen`, the stored lift the chart lane reads its domain from.
- `measure/rectangle-lanes/`: the measurement (`README.md`, then `mesh-suite.md`, `sweep-modules.md`, `tour-tess-budget.md`, `wild.md`, `pins-mesh.md`).
- `work/tesslane/a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays.md`, `the-chart-lanes-cone-lattice-has-no-cap-on-columns-times-rows.md`, `a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered.md`.
- `docs/DESIGN.md`: D9 (byte-identical replay), `[tolerance.chordal]`, and whatever else of it bears on this.

## What exists

`mesh::tessellate` meshes a curved analytic face on one of two lanes. A face whose boundary is a rectangle of the chart's own iso lines (a whole cylinder wall, a cone frustum, a sphere cap or zone, a torus band, a spindle band) goes to the **curved lane**: it lays an nu by nv grid on the rectangle, finds each boundary vertex's place by inverting the chart at carrier points (`walk.rs`), and has its own rules at a pole, an apex and a seam. Every other curved face goes to the **chart lane** (`trimmed.rs`): it reads the face's domain from the lifts the body stores, lays a lattice from one table row per chart, triangulates the boundary's chord points with the lattice, and corrects any triangle its certificate reads over δ. Since PR 7615 every chart on both lanes sizes at δ and the certificate decides.

The plan's final state is one lane. Its last unit says a rectangle is "the chart lane's case in which every boundary point is on a lattice line", that moving rectangles over leaves one reader of a loop's place in its chart, one roster of charts, one pole rule and one lattice emitter, and that `curved.rs`, the walk and its doors retire. The plan left that unit to the owner (Ev), with a density measurement owed per chart, and the unit's file says: "If the chart lane cannot match the curved lane's density on rectangles, the answer is to stop at unit 4."

## What the measurement found

Every face the curved lane takes was meshed on both lanes at δ, 2δ and δ/2, over `mesh`'s suite (7,190 distinct bodies), 69 of `sweep`'s test modules (1,451), the tour's budget set (52) and the wild corpus (4). Triangles, chart lane over curved lane, per face at δ:

| chart | mesh suite | sweep | tour |
|---|---|---|---|
| cylinder | 3,466 faces, all exactly 1 | 2,502, all 1 | 189, all 1 |
| spindle | 23, all 1 | 59, all 1 | none |
| torus | 1,876: median 1, max 6.17, min 0.67 | 199, all 1 | 81, all 1 |
| sphere | 1,527: median 1, max 1.333 | 504: max 1.29 | 125: p90 1.25 |
| cone | 1,735: median 11.5, p90 51, max 6,151, total 29.0 | 195: median 2.84, total 2.73 | 26: median 2.66, total 4.62 |

- **Cone**: the whole difference is rows. The chart lane's cone arm lays 2 to 2,050 rows where the curved lane lays one strip; boundary points are identical on every face; neither lane corrects. On 1,112 of 1,639 cone faces the rim's chord points are not on the chart lane's lattice columns. The ratio rises as δ falls. One needle frustum's lattice is a 5.4 GB allocation.
- **Sphere**: every face whose ratio is not 1 is a pole face at nu = 2: the curved lane's pole rule makes 3 columns, the chart lane's doubles to 4.
- **Torus**: 7 fillet quarter-bands are coarser on the chart lane (0.67) and within δ; one torus with δ above its tube radius takes fold points (6.2 times).
- **Every mesh both lanes made** is wound on both, closed wherever it is closed on either, and within δ by sampled distance (worst chart-lane face 1.000 δ on a cylinder).
- **Faces the curved lane meshes and the chart lane does not** (mesh suite, distinct faces, cause read at the raising site): 8 whose outer loop does not close in the chart, `DomainUnread { OuterOpen }` (a sphere or cone cap bounded by one rim, a cylinder face with one rim, a torus bounded by one meridian, a seamed cap: the loop winds once in u or v and the curved lane closes it through the pole or the period); 5 with no stored chart image, `LiftGap` (hand-built test witnesses and a re-charted body); 1 short cone band, `DevelopedMerge`; 1 slit ball, `SelfTouchingTrimLoop`; 1 torus, `FoldedTriangle`; the thin lemon's spindle faces panic the chord census in `sweep`. The other way, none.
- **Time per face**, chart over curved, median: cylinder 0.82 to 1.20, sphere 1.25, torus 1.1 to 1.2, spindle 1.5, cone 2.5 to 6.
- **What would move** if rectangles went to the chart lane as built: 34 of `mesh`'s 589 tests (the D9 goldens on 24 of 64 body/δ pairs, five triangle-count pins, six rows about the curved lane itself, 14 refusal changes, 2 allocation aborts); 38 of 1,585 face rows of the tour's budget (24 sphere, 14 cone).

## What needs deciding

What is an iso-rectangle face meshed from, and by what code, in the final state? Say what the measurement is evidence of: the claim that a rectangle is a case of the chart lane, or the chart lane's arms as they stand, or something beneath both. What does a cone face lay, and why do two lanes disagree about it? Which pole rule is the rule? What is the domain of a face whose outer loop does not close in its chart, and who knows it? What becomes of a face that stores no chart image? What does `[mesh.sizing]` say of lanes afterwards, and does the unit's stopping rule ask the right question?

State the design you recommend as a final state of the code and of the text, say what in the ratified or planned text you would change, and say what is the owner's to decide and what is not a question.
