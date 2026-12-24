---
id: a-cylinder-rims-level-is-recovered-by-a-dot-product-that-loses-a-short-faces-height
kind: issue
title: A cylinder face's rim levels are recovered as (centre − origin)·axis, which on a tilted frame far from its origin costs a short face up to 1.8e-8 of its area
status: closed
opened: 2026-10-03
priority: P3
cost: E
closed: 2026-12-24
---


## What

`cylinder_boundary` (`crates/geom-brep/src/props/curved.rs`) reads each
rim's level as `v = (centre − origin)·axis`. The Green form now sums
against the face's mid-level, so it adds no cancellation of its own
(`cylinder_green_conditioning`, ≤ 1e-14 on frames along +Z), but the
level itself carries the rounding of that dot product: three products
of coordinates of size `|centre − origin|`. On a tilted axis with the
face far from the surface origin, a short face's height `hi − lo` is a
difference of two such levels, and its relative error grows as
`|centre − origin| / (hi − lo)`.

Measured by TANG's delta review of PR 3851: up to **1.8e-8** relative
area error on tilted, off-origin frames. The fix-pass row
`a_tilted_axis_off_the_origin_keeps_the_conditioning` (axis
`(1, 2, 2)/3` through `(3, −2, 5)`, a 4 mm face 40 m along it) holds
1e-12, not 1e-14, for this reason.

## The shape of a fix

Read a face's heights relative to one of its own rims: `v_i − v_0 =
(c_i − c_0)·axis`, a dot product of a SHORT difference, so the error
scales with the face's own extent rather than its distance from the
origin. The anchor only needs one level, and the extent check
(`props_face_extent`) the differences.

## Re-homed from FLUX to FLUXTAIL (2026-10-10)

(FLUX orchestrator) FLUX measured 125.5 budget points against 30 and was cut on its priority seam: FLUX kept the curved closed-form arms. FLUXTAIL collects the curved arms' numeric honesty rows: rim levels, chord lengths, span folds and bounds that cancel, drop a refusal or depend on the frame, under FLUX's closed forms. The id and the body above are unchanged; the move may have set `priority`, `cost` or `status` in the header.

## Closed (NEARPOINT, 2026-12-24)

Cured by PR 9570 (`d9347ca7ce`), whether or not topo slides the origin. The area no longer reads `cylinder_boundary`'s `(centre − origin)·axis`. Instead `cylinder_chart` reads each rim's level against the face's anchor (`rise_of`: `difference_dot(centre, anchor.lever, k) − offset·k`), and the area is `R·|Σ rise·du|`.

The witness is the axis `(1, 2, 2)/3` through `(3, −2, 5)`, with a 4 mm face 40 m along it. Read straight through geom-brep and through topo's slide, the two areas are bit-identical. Against the exact area of the stored record, the error is 4.6e-15 at ε 1e-12, 1e-9 and 1e-6. At 400 m, 4 km and 40 km along, and for a 0.1 mm face, it is 7e-17 to 1.8e-16.

`cylinder_green_conditioning::a_tilted_axis_off_the_origin_keeps_the_conditioning` still asserts 1e-12 against the product form. That reads 2.9e-13 because the posed centres round at 40 m: the record's own height is 0.0039999999999989671. A 1e-14 row would need the record's height as its reference.

`cylinder_boundary`'s origin-relative levels still feed the extent and the parse. That part is `a-cylinder-face-is-re-anchored-before-its-parse-because-the-parse-reads-its-axis-point`, dispatched on `nearpoint/cylinder-axis`.
