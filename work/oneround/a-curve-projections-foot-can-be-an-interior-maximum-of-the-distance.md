---
id: a-curve-projections-foot-can-be-an-interior-maximum-of-the-distance
kind: issue
title: a projection's foot can be an interior maximum of the distance
status: open
opened: 2026-12-18
---


`geom`'s projectors (`crates/geom/src/curves/projection.rs`, `crates/geom/src/surfaces/projection.rs`) and the reading door (`crates/geom-brep/src/stopped_foot.rs`) take a foot as a point where the distance is stationary along the curve or surface, within the band: the residual along it reads zero. A stationary point can be a local **maximum** of the distance (a point inside a curve's evolute, near a centre of curvature on the convex side), and nothing reads which. Newton converges to maxima as readily as minima: the PR 9446 design round measured 5,754 of 46,408 off-curve settles on main by one filter (the second derivative of the squared distance, read as a sign) and 1,977 by another (no lower distance within ±1e-6 in the parameter). They predate PR 9446, where the cosine test settled them the same way.

Whether a foot must be a minimum is a question about the word, not settled by the design round (one designer would read the Newton denominator's sign as a pose; the other leaves it), and it is not that PR's: a maximum's distance still bounds the point's distance from the curve above, so a consumer that bands the distance is not misled about nearness, only about which point of the curve is nearest. A consumer that takes the parameter as "the nearest point" is.

Done when: a ruling says whether a foot must be a local minimum, and, if so, the door reads the second-order sign at the band (`f″ = |C′|² + C″·r`, a pose) and the consumers that read a foot's parameter are listed with what they do at a maximum.
