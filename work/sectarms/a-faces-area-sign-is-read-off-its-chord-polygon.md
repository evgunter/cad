---
id: a-faces-area-sign-is-read-off-its-chord-polygon
kind: issue
title: A trimmed face's area takes its sign from an f64 polygon through its chords
<<<<<<< HEAD
status: open
opened: 2026-12-23
=======
status: closed
opened: 2026-12-23
closed: 2026-12-23
>>>>>>> origin/main
priority: P1
cost: M
---

Found by PR 10039's review (2026-12-23) and measured on main at 70822dc92.

`polygon_winding` (`crates/geom-brep/src/props/quad/trimmed.rs:2560`)
takes the shoelace sum of the `f64` polygon through a trim loop's chord
points as the loop's winding, and the area is multiplied by its sign.
Nothing holds the polygon to the image's own turning. An image that bulges
between two chord points folds the polygon, and the sign comes out wrong.

**Measured:** a face of true area 0.192088 has a held area of
[-0.19319, -0.18994], settled at level 0. All six variants run on main
settled wrong. Taken alone, such a face is refused as `DegenerateFace`,
though it is valid. The flux, and so a volume, does not read the sign: it
held in 210 variants.

**By reading, not yet run on a body:** a body's surface area is the sum
over its faces, and no walk asks a face's extent
(`work/quad/no-walk-asks-the-face-extent-gate.md`). A face that reads −A
beside larger faces leaves the sum positive, so `surface_area` would be low
by 2A with a pad that does not cover it, and nothing would refuse. If a
body that the kernel builds reaches this, it is P0.

**What is owed:** the sign proved of the image itself, or no area. PR 10039
adds a second reader (`by_density`), and its lane has the fix.
<<<<<<< HEAD
=======

## Closed (2026-12-23, `sectarms/first-reading-unbudgeted`)

`Winding` (`crates/geom-brep/src/props/quad/trimmed.rs`) proves the sign
of the images: their signed chart area, enclosed with every lune and the
closure counted. A level that does not prove it reads the area as the
magnitude of Green's sum, which holds the area whichever way the loop
winds. The rows are `a_folded_polygon_turns_no_area_over` and
`folded_polygons_areas_are_held`. No body reaches the
body-level reading above, as far as the review could build one
(2026-12-23). `mef` refuses to split a spline wall by a folded strip
(`PcurveMint { SplineChart }`). Four thin plates under a V-shaped top hold
their closed-form area and volume, at ε 1e-9 on main and at 1e-9 and 1e-12
on this branch; main refuses them at 1e-12, on the span limit. That is no
proof: an imported edge with an uneven parametrization was not tried.
>>>>>>> origin/main
