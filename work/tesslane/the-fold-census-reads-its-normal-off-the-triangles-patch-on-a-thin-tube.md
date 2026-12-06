---
id: the-fold-census-reads-its-normal-off-the-triangles-patch-on-a-thin-tube
kind: issue
title: the fold census reads its normal off the triangle's patch on a tube thinner than a chord's sag
status: closed
opened: 2026-12-06
priority: P1
cost: M
parent: rectangle-faces-move-to-the-chart-lane
branch: tesslane/fold-read
closed: 2026-12-06
---


Found by the rectangle measurement (`tesslane/rectangle-measure` @ `93acc026d7`, `measure/rectangle-lanes/thin-torus.md`; the branch does not merge). A condition of unit 6 (`rectangle-faces-move-to-the-chart-lane`), and a defect on main without it.

## What it is

A triangle of an analytic face is folded when its normal is not on the outward side of its face's normal (`validate::wound_against`). Every reader takes the face's normal at the same place: the triangle's flat centroid, a point off the surface, handed to `geom_brep::implicit_outward_normal`, which answers the carrier's normal at that point's foot on the WHOLE carrier. The readers are `trimmed.rs`'s emit pass and its ruled walk (through `chart_table::AnalyticRow::outward`) and `join::held`.

On a torus whose tube is thinner than a chord's sag, the flat centroid of a sound triangle lies past the tube's core circle, its foot is on the far side of the tube, and the normal there points the other way: the triangle reads folded. The triangle's own patch is not where the normal was read.

Measured on `review_m2_pr6_errors`'s `extreme_torus` (radii 10 and 0.05; built by the public revolve; valid at rest, tiers 1 to 3), on one of its two half-tube faces:

- on the chart lane's first build at δ 3, 1.4, 0.7 and 0.35, every triangle (64, 72, 104, 144) reads folded under the shipped read, and none under a read of the normal at the surface image of the triangle's chart centroid;
- with the shipped read the lane then refuses `FoldedTriangle` at δ 3 and 1.4 and takes 642, 1,092 and 492 triangles at δ 0.7, 0.35 and 0.18; with the chart-centroid read it takes 64, 72, 104, 144, 200 and 280 at δ 3 to 0.09, the curved lane's count at every δ;
- "reads folded" is a strict subset of "the foot left the triangle's patch": on the other half-tube face half the feet leave their `v` span and none reads folded;
- the curved lane's own triangles of that face all read inward under the shipped read at δ 3 to 0.35 (100 of 200 at 0.18, none at 0.09), and `join::held` makes the same read. The curved meshes pass the join there; whether `held` did not run on them or did not refuse them is not measured.

It reaches every torus and spindle face the chart lane takes on main where a chord's sag exceeds the tube radius: a refusal where the face meshes, or several times the triangles, never a wrong mesh.

## The fix

One read of a triangle's winding against its surface, at a point of the triangle's own patch: the surface's normal at the image of the triangle's chart centroid, the corners' own chart copies averaged (every reader already holds them). `validate` owns the read once; the emit pass, the ruled walk and `join::held` call it, and no reader hands a flat centroid to the carrier. `wound_against`'s doc ("its face's outward normal at its centroid") and `outward`'s ("at the foot of `p` on its carrier") say what the code does after it.

What the fix must not do: pass a triangle that is folded. The read has to hold where a chart copy is a pole's or an apex's (the corner's `u` is a copy's, and the normal at a pole is the limit along that copy's meridian), on a seam triangle (copies a period apart are the triangle's own), and under a face whose sense is reversed.

Rows: `extreme_torus` at δ 3, 1.4, 0.7, 0.35 and 0.18 meshes at the counts above (red on main at each); a folded triangle on each analytic chart still reads folded (the rows that pin a fold today stay red-capable).

Tier: single review on Fable 5.2, FULL (claims: no folded triangle passes; a sound triangle on a thin tube does not read folded; the three readers make one read; nothing that meshed refuses or moves but where this defect moved it). Reason: the change is small and can be read, on a check whose failure is a wrongly wound mesh; unit 6's reviewers read the same check again over every face.

## Closed

2026-12-06, on `tesslane/fold-read`. Measured before the change, the item's statement held to the triangle: with face 4v1 handed to the chart lane, `FoldedTriangle` at δ 3 and 1.4 and 642, 1,092 and 492 triangles at δ 0.7, 0.35 and 0.18; face 3v1 at the curved lane's counts. On main the route hands both faces to the curved lane, so the row (`trimmed::tests::a_tube_thinner_than_its_sag_meshes_on_the_chart_lane`) hands them to the chart lane itself (`Routes::with_trimmed`, test-only).

The read is `validate::folded`: the surface's outward normal at the image of the triangle's chart centroid. The emit pass and the ruled walk call it through `AnalyticRow::folded`, and `join::held` through its `folded` closure; `AnalyticRow::outward` and `validate::centroid` are gone. Both faces now mesh at 64, 72, 104, 144, 200 and 280 triangles at δ 3 to 0.09. `validate::tests::a_fold_reads_at_its_own_patch_on_every_chart_under_either_sense` holds the read on every analytic chart under either sense, at a pole, at a cone's and a spindle sheet's apexes, across the seam, and on the thin tube.

The open end on the join: `held` did not run on the curved lane's triangles of this body. No side is split there at any δ from 3 to 0.09 (no piece made, none held), and the curved lane reads no fold of its own, so nothing read those triangles' winding against the face.
