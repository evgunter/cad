---
id: the-teapots-handle-union-meshes-and-the-montage-draws-it-apart
kind: issue
title: The teapot's handle ∪ vessel builds and meshes, and the montage still draws the handle as its own body
status: closed
opened: 2026-12-02
closed: 2026-12-06
priority: P1
cost: M
pr: 8540
branch: splice/teapot-joined-pot
---


Filed by TESSLANE's unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(branch `tesslane/projected-spline-trims`), which retires teapot wall 2.

## What

The teapot's handle ∪ the opened vessel (`demos/tour/src/teapot.rs`
`wall_probes`) builds, validates and now MESHES: the section edge between
the vessel's sphere and the handle's torus stores a projected spline image
on either face, and the chord pass sizes it from that image's speed bound
read span by span (`geom_brep::Pcurve::speed_bound`). Measured on that
branch at ε 1e-9: closed and wound at δ 2e-2, 5e-3, 1e-3 and the scene's
2e-4.

`teapot::wall_probes` asserts the union's mesh closed and wound on every
pass, wall 2's entry is gone from `walls::CURVED_JOIN_STOPS` and from
`curved-demo-joins-build`'s `blocked_on`, and the scene's caption, story
and notes say the handle joins, meshes, and is drawn apart. What the
wall's retirement asks for is not done: the montage, the STL/STEP exports
and the gallery document still carry the handle as its own body
(`teapot::stops`, `gallery_document`), and the caption still counts four
solids. Shipping the union moves rendered frames, so it re-baselines them.

Not measured: the joined pot's mesh at ε 1e-6 and 1e-12.

## Closed

PR 8540 (2026-12-06). The handle is drawn joined: at ε 1e-6 and 1e-9 as part of the one union of the vessel, the handle and the spout the montage, the exports and the gallery document carry (see `the-teapots-spout-union-builds-and-the-montage-draws-it-apart`'s Closed note for the table). The handle ∪ vessel union alone was measured at the two ε this row left open: `teapot::wall_probes`, which holds its mesh closed and wound at δ 2e-4, passes at ε 1e-6 (152 s) and 1e-12 (106 s). At 1e-12 the whole teapot's union stops at the spout's join (wall 3), so the four parts are drawn apart there and the caption says why.
