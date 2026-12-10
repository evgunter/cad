---
id: a-cone-cell-near-two-shared-rulings-at-a-tiny-end-reads-local-at-zero-ofs-last-arm
kind: issue
title: A cone cell that reaches a frustum's near-zero end holds both of the rulings the two halves share, so zero_of's last arm reads it Local at every depth: four census tests refuse Departure with no curved exit
status: closed
opened: 2026-11-23
priority: P0
cost: M
closed: 2026-12-08
refs: [a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex]
---


## Finding

From `embed/cone-image` (2026-11-23), tracing the 24 cone/cone tests of
the per-solid census (`measure/gate/census-c2a0c41f40.json`) on the
landing branch `3e433e678` with the gate asking
(`embed/cone-image-measure`, `measure/cone-image/before-detail.txt`).

Four of the 24 hold no `FocalSection` row and take no curved exit, so
they are not the section-ellipse cause the other 20 had
(`curved-presentation-reads-plane-and-cylinder-images-only`). Each
refuses `Uncertified { Departure }` between the two halves of one cone,
across a ruling they share, and both faces read `Local` at `zero_of`'s
arms (`crates/topo/src/injective.rs`), mostly its last one (`_ =>
Local`), at every depth:

| test | payload | `CVL zero_of` last arm / corners arm |
|---|---|---|
| `mesh::all winding_rows::the_cut_frustum_meshes_with_thin_triangles_resolved` | `3v1`/`5v1` across `2v1` | 29,870 / 33 |
| `mesh::all winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it` | `3v1`/`5v1` across `2v1` | 29,870 / 33 |
| `mesh::all split_rulings::a_ruled_face_with_a_split_ruling_meshes` | `1v1`/`2v1` across `1v1` | 14,543 / 4,427 |
| `sweep::all a_cone_apex_on_a_plane_through_it::a_cut_along_two_rulings_through_a_wrap_tipped_apex_refuses_the_pinch_by_name` | `2v1`/`4v5` across `1v1`, `3v3`/`4v1` across `15v3` | 1,192 / 583 (and 1,930 at `present_chart`'s `sides_are_the_faces`) |

The traced cells of the first (`CVT`): `3v1` at `u ∈ (6.277, 6.283)`,
`v ∈ (−2.76e-3, −2.83e-8)` against `5v1` at `u ∈ (0.515, 0.522)`,
`v ∈ (−1.38e-3, −2.83e-8)`, near vertices `2v1`, `5v1` and near BOTH
shared rulings (`ex = [2v1, 7v1]`), `Err(Local) | Err(Local)`. The
frustum's small end is `2.83e-8` from its apex in `v`, so a cell that
reaches it is within reach of both rulings the halves share, whatever
its `u`.

**Unchecked:** which combination of zero sides and loose vertices the
last arm met (two zero sides on one axis, or two loose vertices); the
print is on the arm, not on its operands. Whether
`the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex`
("a two-ruling corner with no plane") names the same cell.

These four rows are unchanged by `embed/cone-image`
(`measure/cone-image/after-detail.txt`): all four refuse the same pairs.

## Count

4 tests of the census, valid bodies. Cheapest:
`mesh::all winding_rows::the_cut_frustum_meshes_with_thin_triangles_resolved`
(1.1 s).

## 2026-11-23 — a fifth sighting once the section corner is read (`embed/cone-image`)

`mesh::all reach_probes::a_needle_funnel_cut_at_its_apex_refuses_typed`
(2.1 s) left the section-corner exit with `embed/cone-image` and now
ends here: `Uncertified { a: 4v1, b: 6v1, shared: Edge(2v1), arm: Departure }`,
1,739 `CVL zero_of` at the last arm and no curved exit left
(`measure/cone-image/after-summary.txt` on `embed/cone-image-measure`).

## Re-measured on main (2026-12-08, embedcone/apex-remeasure)

Main `40a4c3e886`, f64 (every test builds at f64). The gate is not on
main, so each test was run with the verdict door asked of every finished
body and printed, never acted on (`TMP_GATE` on
`origin/embedcone/apex-remeasure-measure`, `measure/embedcone-apex/`,
hosted `probe.yml` run `48229118607`); `zl` counts the ask's `zero_of`
`Local` exits (touched-with-no-zero arm, last arm).

| test (as filed) | on main | asks | verdict |
|---|---|---|---|
| `winding_rows::the_cut_frustum_meshes_with_thin_triangles_resolved` | same name | 6 | all `Embedded` |
| `winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it` | same name | 1 | `Embedded` |
| `split_rulings::a_ruled_face_with_a_split_ruling_meshes` | gone; the module's rows were rebuilt against the unsplit solid. All 24 `split_rulings` tests run: 21 all `Embedded` (`a_notched_wall_with_a_split_ruling_answers_as_the_unsplit_wall` 36 of 36) | 1,736 | 3 tests refuse, none on two cone faces: see below |
| `a_cone_apex_on_a_plane_through_it::a_cut_along_two_rulings_through_a_wrap_tipped_apex_refuses_the_pinch_by_name` | now `a_cut_along_two_rulings_through_the_apex_measures_the_pinched_face` (one pinched cone face, no halves) | 28 | all `Embedded` |
| `reach_probes::a_needle_funnel_cut_at_its_apex_refuses_typed` (the fifth) | now `…_meshes_at_every_delta` | 20 | 16 `Embedded`, 4 refuse, below |

**`zero_of`'s last arm is reached by none of them** (`zl = [0, 0]` on
every refusing ask of these tests), so there are no operands to print.
On main the arm is `_ => Local` after `[c, d]` on two axes: it is two or
more zero sides with two on one axis. Two loose vertices no longer reach
it; they read `Zero::None` (`[] =>` with no single point). The arm is
still reached elsewhere, on a plane and a cone sharing both rulings
through the apex, with operands two zero sides `XLo`/`XHi` (row 1's
re-measure, `r1_apex_down` and `r1_other_half_angles`).

**The needle funnel now runs out of pairs, plane against cone.** Four
asks (one per δ), each `Budget(Pairs)` at 39,908 / 1 / 65,531, 44 s:
cone `1v3` across edge `6v3` from plane `5v1`, depth 29, cone cell
`u ∈ (5.39693, 5.39731)`, `v ∈ (9.9e-6, 4.0e-5)` presented
`Structural(Edge(2))`, plane cell `u, v` within `2.1e-7` of its origin
presented `Local` (not at `zero_of`), apex vertex `4v3` in reach. No
cone/cone pair, and none of the row's exit.

**The three `split_rulings` refusers** (`a_run_of_three_on_a_cut_cone_face_meshes`,
`a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes`, 3 asks each;
`two_runs_anchored_by_the_apex_on_a_cut_cone_face_mesh`, 3) are a plane
read by its section curve, or `Local`, against a cone `Structural` at the
section's vertex or at an edge, at depth 40 short of the apex: the section
corner, not this row
(`work/embedchart/curved-presentation-reads-plane-and-cylinder-images-only.md`'s
plane/cone instances).

**Disposition: answered.** The four cone/cone tests hold on main, and the
fifth sighting no longer reaches `zero_of`. The needle funnel's
`Budget(Pairs)` at the apex (a cone stuck at an edge beside a plane
`Local` within `2e-7` of the apex) is a different reading, filed as
`a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex`.

## Closed (2026-12-08, EMBEDCONE orchestrator)

Answered: the census tests this row named hold on main, and `zero_of`'s last
arm is reached by none of their refusing asks (the section above). The one
refusal left among its sightings, the needle funnel's `Budget(Pairs)` beside
the apex, exits elsewhere and is its own row,
`a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex`
(P1: a valid body a split builds, refused).
