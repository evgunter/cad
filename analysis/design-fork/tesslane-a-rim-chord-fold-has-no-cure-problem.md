# The problem: a triangle past a rim's chord folds, and neither lane of the mesher takes it apart

You are a designer weighing a design question in `evgunter/cad` (a B-rep CAD kernel in Rust) before it goes to the project's owner, Ev. Read `docs/prompts/designer.md` in full first: it binds you, and it says what your report is. Your reading checkout is `/root/.local/share/cad-work/tesslane-fork8` (main at `d8a49d378ae`, read-only: do not edit, build or run anything there, and read nothing else under `/root/.local/share/cad-work/`). This statement gives the problem and where to look. It gives no candidate answers: the options are yours to find.

## What needs deciding

On a surface of revolution, a mesh triangle with one side on a chord of a rim circle (radius R, chord of chart width w) and its third corner at radius ρ, φ in azimuth from the chord's middle, is wound against its face when the corner lies past the chord's line seen down the axis: ρ·cos φ > R·cos(w/2) on a torus's inner half, as measured (the mirror statement where the face's sense is the other way; computed by the lane, not derived here for every surface). The mesher promises every triangle wound outward (`crates/mesh/README.md`, `[mesh.winding]`), so such a triangle is refused as `TessellateError::FoldedTriangle`. Two lanes meet it today, at the shipped sizing (`sizing::PIECES_PER_TURN` = 8), on valid bodies, and neither gets past it:

- **The walk** (`trimmed::walk_face`, laid by `ruled_walk::Rows::walk`; faces `trimmed::walkable` admits): a frustum whose rims are near in radius (a small step or chamfer on a turned part) and whose two rims take different chord counts. The walk sets a small-rim point near the middle of a large-rim chord, the triangle folds, and the walk refuses with no cure. `work/tesslane/a-shallow-frustum-walks-into-a-fold.md` (P1): a plain revolved body, δ 0.0728.
- **The chart arm** (`TrimmedFace::attempt`, with `inside_point` and `trimmed::mid_cure`): a thin torus less a box, at some positions of the box's face. A lattice node lies past a rim chord; the fold cure adds a point inside the folded triangle, which is nearer the rim and folds again; the points walk onto the rim until the budget (`MAX_FOLD_ROUNDS`) ends or the winding cannot be resolved. `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2).

What should the mesher do about a triangle past a rim's chord, so that these bodies mesh (or are refused for a reason that is true and stated), and where does that live?

## Why it needs deciding now

- Both are refusals of valid bodies today. `TessellateError::FoldedTriangle`'s own doc describes this case and promises the rebuild takes it apart.
- `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md` waits on it: Ev asked for fewer pieces a turn, the expected value is 5, and a smaller N meets both defects more often (a torus of tube 0.25 on ring 1 less a box refuses at N = 5 and meshes at 6 and 8). `[ev]` PR 8752 carries that question; this one is the cure it names as owed first.

## Where to look

- The three rows above; the pieces-a-turn row's "Traces (2026-12-08)" section has the measurements (traces 1, 3, 4, 5 and 6), each saying what was run and what it does not show.
- `crates/mesh/README.md`: `[mesh.winding]`, `[mesh.sizing]` (the step is a first guess and the certificate decides; no safety factor; the rim-chord rule; "The lattice keeps clear of the boundary", whose clearance is `BOUNDARY_CLEARANCE` of a node's own step per chart axis), and the clause on `MAX_ANGULAR_TURNS`. The clearance bullet came through an `[ev]` PR (commit `52412933060`, 2026-11-14, design-fork row 269 in `docs/DESIGN-FORK-LOG.md`); check what Ev decided there before treating it as fixed or as free.
- `crates/mesh/src/trimmed.rs` (`walkable`, `walk_face`, `TrimmedFace::attempt`, `inside_point`, `mid_cure`, `repeat_columns`, `BOUNDARY_CLEARANCE`, `MAX_FOLD_ROUNDS`), `ruled_walk.rs` (`Rows::walk`), `join.rs` (`held`, `point_at`: a side two faces share is split where their patches join), `chords.rs` and `sizing.rs` (how a rim's chords are counted), `chart_table.rs` (`AnalyticRow`).
- `docs/DESIGN.md` `[tolerance.chordal]` (the certified mesher's criterion is distance only).
- Neighbouring open rows that may be the same thing or may not: `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart` (the fold cure near a sphere's pole), `a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta` (cause open), `a-side-the-join-could-split-has-a-piece-that-would-fold-or-fall-under-winding-resolution`, `the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound`.

## What is measured and what is not

Measured by an implementer lane with the raising sites instrumented (local debug runs, nothing hosted): the two refusals, their raising sites, the fold test above agreeing with the fold read on every rim triangle of every traced torus cell, and the cure's points converging on the rim. Not measured: whether the chart arm would mesh the frustum's face if it were sent there; a bound on which bodies reach either; anything on cone faces of the chart arm or on spheres. I have read the lane's reports, not re-run them.

## Your report

As `docs/prompts/designer.md` §5 says: `## For Ev` (forwarded as written, unsigned, read on a phone, the decision first) and `## For the orchestrator`. 150 lines at most. Name no model and no other lane. Say for every claim whether you read it, computed it, or assume it; you can run nothing. If the question is not one for Ev (one answer plainly right, or nothing ratified touched), say so.
