---
id: a-curve-projections-foot-can-be-an-interior-maximum-of-the-distance
kind: issue
title: a projection's foot can be an interior maximum of the distance
status: open
opened: 2026-12-18
priority: P2
cost: M
design: true
---


`geom`'s projectors (`crates/geom/src/curves/projection.rs`, `crates/geom/src/surfaces/projection.rs`) and the reading door (`crates/geom-brep/src/stopped_foot.rs`) take a foot as a point where the distance is stationary along the curve or surface, within the band: the residual along it reads zero. A stationary point can be a local **maximum** of the distance (a point inside a curve's evolute, near a centre of curvature on the convex side), and nothing reads which. Newton converges to maxima as readily as minima: the PR 9446 design round measured 5,754 of 46,408 off-curve settles on main by one filter (the second derivative of the squared distance, read as a sign) and 1,977 by another (no lower distance within ±1e-6 in the parameter). They predate PR 9446, where the cosine test settled them the same way.

Whether a foot must be a minimum is a question about the word, not settled by the design round (one designer would read the Newton denominator's sign as a pose; the other leaves it), and it is not that PR's: a maximum's distance still bounds the point's distance from the curve above, so a consumer that bands the distance is not misled about nearness, only about which point of the curve is nearest. A consumer that takes the parameter as "the nearest point" is.

Done when: a ruling says whether a foot must be a local minimum, and, if so, the door reads the second-order sign at the band (`f″ = |C′|² + C″·r`, a pose) and the consumers that read a foot's parameter are listed with what they do at a maximum.

## Surface saddles too (2026-12-19, PR 9446's second delta read)

The same holds on a surface, where a stationary point can also be a **saddle** of the distance. The review demonstrated it: the degree-2 patch of `z = x² − y²` over `[−1, 1]²`, the point `(0, 0, 1)` seeded at `(0, 0)`: the run stops `Zero` at the saddle at distance 1 with `along = [Free(0), Free(0)]`, and `geom_brep::stopped_foot::foot` accepts it (`foot_on` refuses: the distance is not zero). `project()` from its sweep goes to `(−0.707, 0)` at 0.866 instead. On curves the review counted 2,847 interior maxima among 67,708 off-curve feet, almost all from explicit seeds (one in 14,884 sweep-seeded runs). A ruling on maxima should say whether a saddle is a foot; the second-order reading on a surface is the Hessian of the squared distance (`J` of the 2×2 Newton system) read as a pose.
