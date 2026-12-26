---
id: a-face-past-a-free-edge-can-answer-for-it-at-a-shallow-slope
kind: issue
title: Near a face's unshared edge, below a slope of floor/((K−1)ε), rounding decides where the ray leaves the face, so a face met just past that edge can answer in its place
status: open
opened: 2026-12-01
priority: P2
cost: M
---

Filed by `vgeom/pick-band` (PR 7928) from its graze designers' report.

## Finding

The pick has no graze (`crates/editor-core/src/resolve/pick.rs`,
module docs and `crossed`): a ray meets a drawn face at every slope.
Whether it meets a triangle is the ray's side of each of the triangle's
edges, `dir · ((p − o) × (q − o))`, each read from the ray's point
nearest that edge's lesser endpoint. Where two triangles share an edge,
they read that edge from the same point, so its orientations are exact
negatives and a ray is on one side or the other. A face's UNSHARED edge
has no such partner.

**The residual, as the review left it.** Read beside the edge, the
orientation rounds by the edge's own size, not by the eye's distance
(the review's M1, fixed on PR 7928's branch). What remains is the ray
itself: it is the caller's only to the carry's rounding, about the
admission floor (`ADMISSION_FLOOR`, ~1.8e-12 m, `crates/geom-core/src/tolerance.rs`),
as a height. Near a free edge, a ray at slope `s` to the face leaves the
face where its height above the edge's line changes sign, so that
rounding moves the exit along the ray by about `floor / s`. A face B met
within that distance past face A's free edge can answer in A's place.

At ε = 1e-9 the move exceeds the band (`K·ε` = 1e-8) only below
`s ≈ 1.8e-4` (0.01°). B then has to lie within about `1.8e-12 / s` m
past the edge. Measured on the branch:
`a_far_ray_passing_clear_of_a_free_edge_misses_it` misses every ray
passing 1e-10 m or more clear of a 1 mm triangle from 1000 m at slope
0.1. `a_shallow_crossing_is_a_point_of_its_triangle` sees the ray, at
its parameter, slide up to a few 1e-7 m past an edge at slopes near
1e-12, but stay on the plane. Main's certificate refused such rays at
the determinant rather than answering them.

The designer's model was at
`~/.local/share/cad-work/vgeom-designer-graze-A/m4.py`, a local worktree
that may be gone. It walks rays at slopes from 1e-4 to 1e-12 across a
face's free edge.

## Next step

Decide whether the class is worth a re-pose: for example, reading a
free edge's side as a distance of the ray from the edge's line at the
band, rather than an orientation's sign. Pin it with a row: a face B
just past A's free edge, and rays at slopes below the bound.

## Read 2026-12-26 (nothing run)

The first paragraph's mechanism has moved, and the residual has not.
- Membership in `crossed` (`crates/editor-core/src/resolve/pick.rs`) is now `side_of`, the exact sign of the orientation on the `f64` inputs (`geom_core::exact::line_side`). The reading beside the edge's lesser endpoint is left for the corner weights only, which place the point and do not decide the hit.
- So for the `f64` ray and corners in hand, a free edge has no rounding of its own. What remains is what the row calls the residual: the ray (and any carried corner) differs from the caller's by the carry's rounding.
- This narrows the next step: a pin has to go through a carried ray, not `ray_triangle` on a ray given directly, which is exact there. `a_far_ray_passing_clear_of_a_free_edge_misses_it` is the row beside it.
- The title's "rounding decides where the ray leaves the face" now reads as the carry's rounding only.
