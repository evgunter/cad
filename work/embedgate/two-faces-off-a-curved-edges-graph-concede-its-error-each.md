---
id: two-faces-off-a-curved-edges-graph-concede-its-error-each
kind: issue
title: Under a curved edge's graph each of the two faces still concedes the edge's error for itself
status: open
opened: 2026-12-28
priority: P2
---

## Finding

`one_spread` in `crates/topo/src/injective.rs` holds how far two faces' images of what they share lie past each other, across the separator, to one ε. Under the graph of a curved edge there is no value of that spread read: `zero_off` has no form of `ψ` along a side or a curve there, but for a line side of a plane. So the pair is certified as before, each face's image within ε of the edge, and the two could lie up to 2 ε past each other.

**What it concedes today.** In the fast sets of topo and sweep, four tests hold a body certified this way, and some twenty rows. I sampled the two faces' images of the shared edge at 17 parameters of every such pair of cells, at ε 1e-9 (2026-12-28):

| Test | The two images apart, at most |
|---|---|
| `a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out` | 3.4e-5 ε |
| `a_two_arc_spheres_cavity_holds_across_its_poles` | 2.8e-6 ε |
| `an_embedded_triangle_loft_holds` | 1.2e-7 ε |
| `a_cube_with_a_spline_edge_is_asked_off_one_reading_of_it` | 5.6e-8 ε |

These are samples and not bounds. The slow tests were not counted.

## Next

Where the two images are closed forms (a circle on a plane, a cylinder or a sphere), their difference from the edge's own circle is one too, its coefficients formed before any parameter is read, so the spread is read as tight as the data. For a spline edge, its net's difference from each face's image would have to be bounded over a piece. Refusing the pairs with no value read would refuse the first, the third and the fourth of these bodies.
