---
id: two-faces-of-one-torus-across-a-seam-of-two-shared-edges-are-offered-no-graph
kind: issue
title: Two faces of one torus across their seam are parted by nothing at a vertex where the seam is two shared edges: graph_pieces names its edge by a curved zero, and both zeros are straight sides
status: closed
branch: embedgate/a-seam-of-two-shared-edges
pr: 10151
priority: P1
opened: 2026-12-23
closed: 2026-12-24
---


## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on
`germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint`, on
main with PRs 9967, 9971 and 10029 and the obtuse-corner change. The three
bodies read each refuse on such a pair: `1v7`, `5v3` at vertex 11v3 across
edges 1v3 and 22v3; `4v1`, `5v1` at 2v1 across 4v1 and 5v3; `6v5`, `10v5`
at 21v3 across 6v5 and 32v3.

The two faces lie on one torus, either side of its seam, a parallel along
the top or the bottom of the tube. The other donut's section meets the seam
at the vertex, so the seam is two shared edges there. Both faces are read,
each by a coordinate side along both edges, and the cells holding the
vertex split to the depth floor. Cells holding one of the seam's edges
certify.

**Read off the code, not logged:** across two shared edges `graph_pieces`
(`crates/topo/src/injective.rs`) takes the edge of its graph from a curved
zero (`Zero::Curve`) of either face. Here both zeros are sides
(`Zero::Side`), so it offers none. The circle's own plane is tangent to the
torus along that parallel, so no plane through the two edges parts the
faces either, and each face lies on the other's carrier.

**Logged on all three placements** (2026-12-23), the pairs `1v7`, `5v3` at
11v3; `6v5`, `10v5` at 21v3; `2v7`, `10v7` at 1v1; and `6v3`, `7v3` at 23v3:
in the cell holding the vertex both faces are read by a side along both
edges. The seam is one conic on each face (`one_conic`) and `on_edges` holds
on each, but neither side has parameters: a side is given them along one
edge only. The circle's parameter wraps at the vertex in all four, one edge
ending there at `2π` and the other starting there at 0.

## What a fix needs

The graph over the seam's circle, named by a side where the two edges lie on
one circle and meet at the vertex. Both sides are then zero along one
carrier; the piece has to hold both edges' parameters on it.

## What the unit does

A side along two edges of one stored circle has the circle's parameters, off
the one edge's own row, where the other edge's row is the same map at both
its ends up to one whole number of turns (`seam_params`). Where both faces
have such a side along the same two edges, the graph is built over the circle
and lists both (`seam_of`).
