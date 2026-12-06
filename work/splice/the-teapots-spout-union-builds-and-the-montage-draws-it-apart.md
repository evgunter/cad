---
id: the-teapots-spout-union-builds-and-the-montage-draws-it-apart
kind: issue
title: The teapot's spout ∪ vessel builds at ε 1e-6 and 1e-9, and the montage still draws the spout as its own body
status: open
opened: 2026-11-29
priority: P1
cost: M
---


Filed by `quad/rational-trimmed-arm` (the row
`a-rational-spline-face-with-a-general-row-has-no-volume-lane`).

## What

Teapot wall 3, the lofted spout ∪ the opened vessel
(`demos/tour/src/teapot.rs` `wall_probes`, `wall3_reversed_probe`), BUILDS
and validates at ε 1e-6 and 1e-9 since the trimmed quadrature lane
measures a face on a rational spline chart bounded by a `General` row
(`geom_brep::props::quad::trimmed`, `Quotient`). The volume gate was the
union's last stop at those ε; at 1e-12 it still stops in the join
(`sectarms/a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`).

`teapot::wall3_probe` now asserts the build at 1e-6 and 1e-9 and pins the
1e-12 refusal, and the scene's caption, story and note say the spout joins
and is drawn apart. What wall 3's retirement asks for is not done: the
montage, the STL/STEP exports and the gallery document still carry the
spout as its own body (`teapot::stops`, `gallery_document`).

## Fix

Ship the joined teapot where it builds: draw the union in the montage
and the exports, re-state the caption (it counts four solids), and
re-derive the gallery row (`demos/tour/tests/gallery.rs`, the teapot's
placements and at-rest findings). Whether the joined body MESHES is not
measured; wall 2's joined pot does not (`walls::CURVED_JOIN_STOPS`), and
the joined teapot carries wall 2's section edge too.

## Measured (2026-12-03, branch `splice/teapot-joined-montage`) — the joined body does not mesh

At ε 1e-6 and 1e-9 the union builds and validates, and `mesh::tessellate`
of it at the scene's δ 2e-4 refuses `UnsupportedCurve` from
`mesh::chords::chart_image` on the section edge between the belly's
sphere and a spout wall: the edge's image on the sphere is a projected
spline, and the trimmed lane bounds a conic's image only. That is wall 2's
stop on the same sphere,
`tesslane/cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm`.

So the montage, the exports and the gallery document keep the spout as
its own body, and the caption says why. `teapot::wall3_probe` now asks
for the drawing at 1e-6 and 1e-9 through `walls::join_wall`, pinned by
`teapot::sphere_trim_unmeshed`, and wall 3's `walls::CURVED_JOIN_STOPS`
entry names the tesslane row. This row is parked on it: when the
sphere arm meshes a projected spline image, the probe fails and the fix
above is the work.

## 2026-12-04 — the joined pot meshes (TESSLANE, `tesslane/projected-spline-trims`)

With the projected-spline unit merged onto main at `080fefddfe`, the spout's joined pot meshes closed and wound at δ 2e-4 at ε 1e-9, both member orders (`teapot::wall3_probe` asserts it). The mesh stop that `walls::CURVED_JOIN_STOPS` named for wall 3 at 1e-6 and 1e-9 is retired with it. What this row asks is unchanged and is now unblocked by the mesh at those ε: the montage, the STL/STEP exports and the gallery document still carry the spout as its own body.

- 2026-12-05 — (TESSLANE, PR 8033) **Un-parked: its trigger closed.** `cone-and-sphere-faces-with-conic-or-spline-trims-have-no-trimmed-arm` closes with PR 8033, and nothing else gated this row, so it is `open`: the montage, the exports and the gallery document can carry the spout joined at ε 1e-6 and 1e-9.
