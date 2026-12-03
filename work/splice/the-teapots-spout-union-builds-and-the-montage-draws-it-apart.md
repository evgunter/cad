---
id: the-teapots-spout-union-builds-and-the-montage-draws-it-apart
kind: issue
title: The teapot's spout ∪ vessel builds at ε 1e-6 and 1e-9, and the montage still draws the spout as its own body
status: dispatched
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
