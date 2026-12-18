---
id: a-point-links-fan-rim-carries-a-hand-written-hundredth
kind: issue
title: The point link's fan rim is sized by a hand-written 1.01 past the face's reach (cleared and chord readings)
status: open
opened: 2026-12-05
priority: P3
cost: E
---


Found by the link's departure unit (`oneround/the-links-cone-takes-the-departure-record`), which removed the tangent link's rim (a cone of directions holds none) and left this one, the picture of points', for its owner.

`topo::link::fan` places the rim of a face's octagonal fan at `reach · 1.01 / cos(π/8)`, so each chord stands at `1.01 · reach` from the point. Its callers are both on the point picture: `FaceSector::cleared` (a planar face with a curved edge, the disc its other edges clear, `reach` the face's cover's far distance from the point) and `FaceSector::chord` (a ruled face read by its chord, `reach` the chord's lever `ℓ`). The `cos(π/8)` is the octagon's geometry; the `1.01` is a hand-written margin. What it buys, by `cleared`'s doc ("every chord stands past the farthest the face stands from `p`"), is strictness past the face's far distance and room for the rounding of `R` and of the rim points `p + t·R`; `chord`'s doc says it "is kept as the honest radius, not for a verdict it changes".

Measured (the departure unit, 2026-12-05, on `5f13b8434`, f64, the `ci` profile of topo, sweep, verbs and pncad, default ε): with the factor at `1.0` in place of `1.01`, 0 of 2,730 link verdicts move (`rest::judge` 1,244, `rest::one_material` 1,486); the only reds are the rows that pin the rim's value (`link::cleared_rows::a_cleared_fans_rim_stands_at_the_faces_far_side`, `link::cleared_rows::a_cleared_sector_is_the_disc_its_other_edges_clear_on_the_faces_side`; the third, `census::lone_vertex_rows::an_edge_fan_reaches_the_faces_far_side`, read the tangent fan and now reads its arm).

Wanted: the rim placed so its chords stand at least at the face's far distance by construction (the reach read from above, the rim's radius rounded outward, the `cos(π/8)` as the octagon's product), with no hand-written factor; or, if strictness is owed, the argument for it stated where the radius is set.
