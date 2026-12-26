---
id: a-moved-arc-beside-a-cones-axis-escalates-its-pcurve-at-a-fine-epsilon
kind: issue
title: A hyperbola's arc 0.1 mm from a cone's axis escalates its pcurve's fidelity once its body is moved, at a fine epsilon
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Filed by `shell/open-conic` (2026-12-26). A unit cone cut by a box whose face
is parallel to the axis, `d` off it, builds and passes as built. The same body
moved (`cone_join_lane`'s `askew`) is refused at rest:
`Pcurve { Certify { Escalated { check: EnvelopeTerm(Fidelity) } } }`, on an edge
of the hyperbola's arc.

| ε | builds and moves | escalates |
|---|---|---|
| 1.37e-12 | d = 1e-3 | 3e-4, 1e-4, 3e-5 |
| 3e-12 | 1e-3, 3e-4 | 1e-4, 3e-5 |
| 1e-11 | 1e-3 to 1e-4 | 3e-5 |
| 1e-10 | 1e-3 to 3e-5 | none asked |

So it is where `d·ε` is under about 5e-16 m²: the reading's enclosure has a
width like the coordinates' rounding over the distance to the axis (its upper
end is 1.5e-12, 2.6e-12 and 1.1e-11 at `d` 3e-4, 1e-4 and 3e-5, the lower
5e-16). The azimuth of a point `d` from the axis carries the coordinates'
rounding over `d`, which is the likely source; I did not trace it.

P3: a typed refusal, at an ε near the least that is admitted, of a cut within a
third of a millimetre of the axis.

## Done when

The four `d` at 1.37e-12 are at rest once moved, and
`a_cut_near_a_cones_axis_builds_as_one_far_from_it_does` asks its 1e-4 there.
