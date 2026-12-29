---
id: a-spline-wall-that-passes-one-point-twice-does-not-mesh
kind: issue
title: a spline wall whose loop passes one point at two vertices refuses to mesh, by three refusals at three epsilons
status: open
opened: 2026-12-25
priority: P2
cost: M
---

A degree-1 square loft (half-widths 1, 1.4, 1 at z = 0, 1, 2) less the box
x > 0.3, y < 0.2, z > 1.5, cut by the plane through the notch's inner
corner on the wall, (1.2, 0.2, 1.5), with normal (0.2, −1, 1). The half
above the plane builds and passes tier 3, from the split and from the
boolean against a box alike: the same faces, edges and vertices, and the
volume of the clipped sections. It has two vertices at that point, on one
point key, one for each stretch of material that ends there. The one outer
loop of its spline wall passes both.

`mesh::tessellate` refuses that wall, at chord 0.05, 0.02 and 0.01 alike:

| ε | the split's half | the boolean's |
|---|---|---|
| 1e-9 | `Triangulation` | `Triangulation` |
| 1e-6 | `UnresolvedWinding` | `UnresolvedWinding` |
| 1.37e-12 | meshes | `PinchWedge` |

At 1e-6 the triangle that it refuses has (1.2, 0.2, 1.5) for one corner
and (1.2000000000000004, 0.20000000000000215, 1.4999999999999982) for
another. Not shown, but it fits all three: the loop's two passes place the
one point in the wall's chart at two places a rounding apart, so the two
passes cross, or do not, by rounding. The other three halves of that body
that were tried, and the body itself, mesh.

`crates/sweep/tests/a_plane_splits_a_loft.rs`,
`a_cut_through_a_notchs_corner_on_a_wall_is_two_halves`, holds the half's
volume, and is to mesh it too once it does.
