---
id: an-open-rim-beside-a-far-shorter-edge-at-its-corner-keeps-no-side
kind: issue
title: Two tangent faces keep no side where an open rim decides over its own length and not over a far shorter edge at the corner
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## Finding

Tier 3 reads an open rim of the sector two tangent faces share as the sagitta
their relative curvature makes over two lengths: the least of the four edges
at the corner, and the rim's own (`tied_faces::Sector::sagitta`). One sign at
both is an answer. Where the least edge is micrometres long and the rim is
not, the first reads Zero and the second is decided, and the pair keeps no
side (`topo::NoSide::SideUndecided`).

Measured at ε = 1e-9 on the poses of
`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`,
two unit rods at right angles with a seam or a rim's vertex turned `d` off a
node: at `d` = 3 and 30 µm the open rim is 2 m long, the least edge `d` or
`√2·d`, often the shared crease itself, and no side is kept. At `d` = 100 µm
the first reads in band, and none is kept either; at 200 µm both decide. The
bodies are valid, and tier 3 refuses none of them.

**On the gate it refuses a body.** With PR 10175's `c52228dab6` on the gate's
tip `2d1d2417a8`, where the finish asks the embedding question, the partner's
seam turned 3e-5 off a node refuses `A ∪ B`: `Uncertified`, `SecondOrder`,
faces 4v3 and 9v1 at vertex 15v1. The pencil of before PR 10175 refuses it
there too.

## Why P1

A pair with no side kept is refused by the embedding question once the
at-rest gate asks it (`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
Ev, on PR 10175 (2026-12-23), accepted that tier 3 is silent until then as a
transitional state "as long as actually fixing it is at least P1".

## Repair shape

Say what length the two faces share along the rim. The least edge stands for
it, since one face may end there; where the least edge is not in the rim's
direction, the sector runs on past it, and the rim's own length from below may
be the one to read. That needs an argument for how far both faces run beside
the rim, which neither edge's length gives alone.
