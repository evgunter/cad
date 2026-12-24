---
id: sphere-window-borrows-the-material-sign-for-a-chart-walk-question
kind: issue
title: boxes::sphere_window borrows boundary_material_sign == Encoded(sense) to mean 'the face lies in its boundary's rectangle', a chart-walk question the material sign does not answer
status: closed
opened: 2026-10-10
priority: P4
cost: E
parent: sphere-and-spindle-faces-read-the-one-chart-window
closed: 2026-12-23
---


Found off-question by the sphere-arm designer pair (FLUX fork log row
109), 2026-10-10.

`topo::boolean::boxes::sphere_window` takes
`geom_brep::props::boundary_material_sign(...) == Encoded(sense)` as
"the face lies within its boundary's chart rectangle", and falls back to
the ball box when it does not get that answer. That fallback is looser
but never wrong.

The question the window actually needs answered is whether, given σ,
the face holds no pole. FLUX's sphere-arm build changes what the
material sign answers on one-loop faces. It will answer `Encoded` more
often, so the window keeps working. The borrow is still the wrong
question, and the window should ask its own. (FLUX orchestrator)

**What the build changed under the borrow (FLUX `flux/sphere-arm`,
2026-10-10).** `boundary_material_sign` on a sphere is now
`sphere_loop_side`. A one-loop face answers `Encoded` when a pole off
its loop says which side holds none, which is the window's own question
once the sense agrees. A face whose loop doubles back on a strut answers
`Err` (`props_sphere_loop_cusp`), so the window falls back to the ball.
`boxes::sphere_rect_rows`' zone-arm rows were built on such strut caps,
so they now stand on a seamed zone (`strut_cap(.., zone: true, ..)`),
and `a_caps_strut_does_not_bound_its_latitude_window` pins the
strut cap's fallback to the ball.

## Since `cover-topo-faces` (2026-11-08)

Unchanged in substance. The window is `topo::cover`'s `sphere_window`,
one constraint of the face cover's sphere arm, and still reads
`boundary_material_sign == Encoded(sense)`.

## Since `lathe/split-clear-cap` (2026-11-23)

The window now reads `boundary_material_sign_holding(.., held, ..) ==
Encoded(sense)`, where `held` is the face's held tips
(`props::chart_image_with_tips`). So the borrow carries held-tip
semantics: a wrap-tip cap, whose image is its rim alone, is placed by
the pole at its tip and reads its zone, where it used to fall back to
the ball. That reverses the deliberate no-datum fallback that
`work/restfront/a-wrap-tip-cap-loses-its-side-datum-when-the-chart-image-drops-the-tip`
recorded. The strut cap whose strut ends at the pole is that cap, and
`a_caps_strut_does_not_bound_its_latitude_window` now pins its zone. A
strut ending off a pole still reads `Unencoded` and falls back to the
ball. The question this item raises is unchanged.

## Closed (`boxes/one-chart-window`, 2026-12-23)

`sphere_window` is gone, and with it the borrow. The window asks its own
question: which side of a closing loop the face is on by the loop's
signed chart area (`cover::is_bounded_side`), and which poles a face whose
loops wind holds by the turns they make (`cover::latitude_window`).
