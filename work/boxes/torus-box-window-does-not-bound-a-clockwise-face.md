---
id: torus-box-window-does-not-bound-a-clockwise-face
kind: issue
title: The torus box window is orientation-blind: it bounds the patch a loop encloses, not the face, so it does not bound a clockwise-wound face's region
status: closed
opened: 2026-10-18
closed: 2026-12-24
priority: P3
cost: M
---


Found in the review of RESTREAD's PR 5269 (`restread/torus-region`),
2026-10-18, by reading.

## What

`boolean::boxes::TorusChartWindow` (the one window walk; its readers
`boxes::face_box`, `census::torus_chart_window` and
`splitting::classify::torus_window_reach`) folds a torus face's
boundary pcurves into a chart rectangle. That rectangle bounds the patch
the loop encloses in the chart. A face whose loop runs clockwise under
its outward normal holds the other side of that loop, the rest of the
torus. The window still answers the patch rectangle, so the box it
yields does not contain the face. `torus_region`, which reads
the side from the loop's orientation, reads such a face as the
complement (`solid_contain`'s `stated_periods_rows`, the clockwise wall
`boxes::tests::torus_wall_clockwise`).

## Reach

Latent. No door mints a clockwise torus face at rest: tier 3 checks the
orientation and the minting doors run the loop counterclockwise. The one
known source was the test fixture `boxes::tests::torus_wall`, whose `mef`
left a clockwise loop under `sense: true`; PR 5269 gave it `sense: false`,
so the fixture is now the patch it describes. The clockwise wall stays
as a row of its own.

## The shape of a fix

Read the loop's winding from the face's sense against the chart's
orientation (the walk already has both), and answer the whole chart, or
no window, where the face is the outside of its loop.

## Since `boxes/torus-window-closed-form` (2026-11-02)

Unchanged in substance. The window's readers are now `boxes::face_box`
and `census::torus_chart_window` alone: the split gate's
`classify::torus_window_reach` is gone and the gate reads
`census::face_reach_in`. The window is now boxed by its closed form
(`boxes::ring_window_extent`) rather than sampled, which encloses the
rectangle exactly and so is as blind to the side as before.

## Since `cover-topo-faces` (2026-11-08)

Unchanged in substance. The window walk is `topo::cover`'s
(`TorusChartWindow`, `torus_chart_window`), read by the face cover's
torus arm, and is as blind to the side as before.

## Closed (2026-12-24, tracker clean-up): fixed

The window now reads the side. `crates/topo/src/cover.rs` reads the loop's signed chart area against the face's sense (`is_bounded_side`) and gives the complement no rectangle, which is the fix this row describes. `torus_wall_clockwise` is one of the rows in that file's tests.
