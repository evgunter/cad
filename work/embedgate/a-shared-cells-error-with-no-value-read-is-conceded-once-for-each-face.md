---
id: a-shared-cells-error-with-no-value-read-is-conceded-once-for-each-face
kind: issue
title: Where a face's zero has no value read off a separator, each of the two faces still concedes the shared edge's error for itself
status: open
opened: 2026-12-28
priority: P1
---

## Finding

`one_spread` in `crates/topo/src/injective.rs` holds how far two faces' images of what they share lie past each other, across the separator, to one ε. It needs a value for each image. Where one has none, the pair is certified as before: each image is within ε of the edge, so the two could lie up to 2 ε past each other. The code names each case in the enum `Unread`:

| Case | When | A body known that is certified so |
|---|---|---|
| `CurvedGraph` | An image on a curved edge under that edge's graph, or under a graph that runs on along a next edge. Two faces read by one of two rims that they share are in it (PR 10264) | Yes, below |
| `Row` | A curve read by its enclosures alone, under any separator, as a cone's section by a plane where that is a parabola or a hyperbola (an ellipse has a value), or a spline face's trim that is no coordinate line | Yes, one |
| `TorusUnderSphere` | A curve on a torus under a sphere through a shared circle | None in the fast sets |

A side on a straight edge has a value under that edge's graph, on a plane, a ruled wall or a spline, where the edge is stored as a line. **A straight edge stored as a spline**, as a loft's strut is, is read as a curved one, and its sides are `CurvedGraph`: a review of PR 12116 had a wall certified 1.1 to 1.9 ε off such a strut, by hand-built cells. Tier 3 should refuse a body that stands so, and none was built.

**A whole body is certified 1.46 ε past itself so.** The review of PR 12028 built and ran it at ε 1e-9, and main certifies it too. It is the bar of `slipped_plane_rows::slipped_round`: a unit square's prism whose side `x = 1` is a hollow cone's wall, drawn in toward its axis by the taper. Its top and that wall share an arc. Each is slipped 0.95 ε into the other and tier 3 passes the body:

| Taper | The top and the wall past each other | Verdict, as built and turned |
|---|---|---|
| 0.9 | 1.46 ε | Embedded |
| 0.6 | 1.32 ε | Embedded |

Both images read `CurvedGraph`. So a plane and a cone on an ordinary round rim reach it.

**What it concedes on the bodies of the test suites**, which nobody slipped, at ε 1e-9 (2026-12-28). I sampled the two faces' images of the shared edge at 17 parameters of every pair of cells certified so, and took the greatest distance from one to the other:

| Test | Set | Case | The two images apart, at most |
|---|---|---|---|
| `a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out` | fast | `CurvedGraph` | 1.4e-5 ε |
| `a_two_arc_spheres_cavity_holds_across_its_poles` | fast | `CurvedGraph` | 4.8e-7 ε |
| `an_embedded_triangle_loft_holds` | fast | `CurvedGraph` | 1.6e-7 ε |
| `a_cube_with_a_spline_edge_is_asked_off_one_reading_of_it` | fast | `CurvedGraph` | 1.1e-7 ε |
| `a_small_cross_drilled_rod_is_embedded_turned` | slow | `CurvedGraph` | 1.5e-2 ε |
| `the_unions_solid_is_embedded_where_a_seam_pierces_its_wall` | slow | `CurvedGraph` | 1.4e-2 ε |
| `a_ball_through_a_wall_is_embedded_in_every_op` | slow | `CurvedGraph` | 8.8e-3 ε |
| `the_ops_of_a_box_face_within_eps_of_a_virtual_apex_are_embedded` | slow | `Row` | 6.8e-7 ε |

The four fast tests are all that there are in the fast sets of topo and sweep, but for rows on hand-built faces, and the same four at 1e-6 and 1.37e-12. The slow ones are the greatest of some twenty in the first part of the slow set, which I stopped short, so there may be greater. These are samples and not bounds. Some pairs gave no reading: their cells hold stretches of the edge that do not face each other.

## Next

- **`CurvedGraph`.** Where the two images are closed forms (a circle on a plane, a cylinder or a sphere), their difference from the edge's own circle is one too, its coefficients formed before any parameter is read, so the spread is read as tight as the data. For a spline edge, its net's difference from each face's image would have to be bounded over a piece.
- **`Row`.** A bound on `ψ` along the row that is not read off the box of the row's points.
- Refusing where no value is read would refuse every body in the table.
