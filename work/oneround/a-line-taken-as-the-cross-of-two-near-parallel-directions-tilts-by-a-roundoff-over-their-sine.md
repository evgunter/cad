---
id: a-line-taken-as-the-cross-of-two-near-parallel-directions-tilts-by-a-roundoff-over-their-sine
kind: issue
title: A line taken as the cross of two directions tilts by a roundoff over their sine, in readers other than the two-line gap
status: open
opened: 2026-12-27
priority: P3
cost: M
---


`Vec3::cross` cancels between near-parallel directions, so the cross over its
length is tilted by a roundoff over their sine. Two lines' gap along it is
`two-crossing-cylinders-gap-rounds-over-their-axes-sine`, now read by
`UnitVec3::cross`. A search of `crates/*/src` for a cross that is normalised,
or divided by its length, within the same function (2026-12-27) found these
readers besides. Each takes a different quantity, so none was converted. No
wrong answer is known at any of them.

| Site | What is crossed | What it decides or places |
|---|---|---|
| `boolean/vtxfac.rs`, two rims' caps | two caps' normals, decided apart first (`NodeCapsParallel`) | `NodeCapLine`: the sign of their line against the node's normal, over the arm |
| `boolean/insert.rs`, `moved_ray` | two sector planes' normals, for two pairs | `MovedRay`: whether the two pairs' lines point one way |
| `intersect.rs`, `plane_plane_section` | two planes' normals, decided apart first | places the section line, and the point on it by a determinant over the sine |
| `curve_pair/polish.rs`, `Along::two_sided` | two curves' derivatives, not of unit length, at a near pair | the pair's height and slack, for `PolishRead::Placed` and the walk's bound |
| `curve_pair/pose.rs`, `line_line` | two lines' unit directions | places a crossing: `the-curve-pair-line-line-crossing-is-read-from-the-carriers-origins-uncharged` |
| `pair_section/ruling.rs`, `axis_distance` | a cone's ruling and a cylinder's axis | the distance between the two lines, over a cell. It charges its rounding: `site-rounding-charges-owed-a-re-posing` |
| `sweep` `blend/build.rs`, the corner's score | two supports' normals | which edge's chart a corner takes |

Not listed: a cross of directions that stand square or are read only for the
cross's length (a tilt, whose rounding is a roundoff and no quotient), and test
code. The search reads one function at a time, so it misses a cross that is
normalised in another.

`axis_distance` and the two-sided pair read the same distance between two lines
as the cylinders do. The first is over an enclosure's cell and the second has no
unit directions, so `UnitVec3::cross` does not take them as they stand.
