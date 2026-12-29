---
id: a-block-cornered-on-a-rim-beside-its-tangent-refuses-as-a-kernel-fault
kind: issue
title: a block whose corner stands on a drum's bottom rim, its end face a slight angle off the drum's bottom and an edge of it beside the rim's tangent, refuses as a kernel fault
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## What

Legal operands, at ε 1e-9 and at the other tolerances the suites run:

- the drum of radius 1 and height 1 on the plane `y = 0`;
- a block 0.2 × 0.2 × 0.3 m with a corner at `(1 + out, 0, 0)` on the drum's bottom rim,
  its end face 0.003 rad off the plane of the drum's bottom, and an edge of that face
  5.634·√ε to 60·√ε rad off the rim's tangent there.

The poses are those of `cornered(out, [off, slope], [down, way])` in
`crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`, with
`slope = −0.003`, the drum's seam at the corner or 1 rad from it, and `out` from
−300·ε·off to 300·ε·off. Of 1,760 operations (`∪` and `∖` in both orders, and `∩`), 300
refuse as `ClassificationInvariant`:

| `off`/√ε | `down` | `way` | refused | the fault |
|---|---|---|---|---|
| −5.634 | 1 | 1 | 100 of 110 | "odd number of surviving crossing records at a vertex pair" |
| −5.634 | −1 | −1 | 100 of 110 | "a germ's sector pair already holds another event's germ" |
| ±5.634, ±60 | ±1 | ±1 | 100, all with `out` at least 30·ε·off off the rim | "a line whose ends straddle a plane face's plane was answered with no crossing strictly inside it and no window" |

The same block with its end face 0.1 rad off the bottom gives none.

## Why

Not traced past the refusals. By reading: the end face and the drum's bottom meet at
0.003 rad, so the line where they meet passes the corner beside the edge, and the readings
of the edge at the rim, at the bottom's plane and at that line each fall on another side of
the band.

## What closes it

Each of the three builds, or refuses as a reading that names its margin; and a row over this
family that holds no `ClassificationInvariant`.
