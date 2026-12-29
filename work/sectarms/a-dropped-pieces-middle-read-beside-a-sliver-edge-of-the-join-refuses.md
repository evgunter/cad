---
id: a-dropped-pieces-middle-read-beside-a-sliver-edge-of-the-join-refuses
kind: issue
title: The middle of a dropped sector reads in band of a sliver edge the join has just made
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-24
pr: 10478
---


Where two coplanar sectors lump, the fate names the piece of the kept
face over the dropped sector by one direction, the dropped sector's
middle (`fate::bisector`, called at `crates/topo/src/boolean/recl.rs:407`
and `crates/topo/src/boolean/vtxfac.rs:1283`), and reads which corner of
the joined body holds it (`crates/topo/src/boolean/fate.rs`, `places`).
The middle is a direction the kernel chose, and the joined body has edges
that neither operand had. Beside one only a little longer than the band,
the middle's side reads in band, though any other direction inside the
sector would name the same piece.

The pose: the beam `[-2, 2] × [-0.5, 0.5]²` and a brick
`1.5 × 1.1 × 1` turned about z by 270° and 21 ε, its corner at
`(0.1, 0.5, -0.5)`. The brick's far corner stands 23 ε past the beam's
side, so the join makes an edge that long there.

- `A ∪ B` and `A ∩ B` refuse on `FateRead::WedgeBeforeArriving` at 8.8 ε:
  the dropped piece's middle is 22.5° off the face's edge, and
  `sin 22.5° × 23 ε` is in band. The other four ops build. Main at `cc38bd4eac3`
  built all six here.
- It depends on where the corner was cut. With the corner's divider square
  to its edge the middle is at 45°, and reads 16 ε at this pose; the same
  refusal then comes at a shorter edge (the brick turned 90° and 10.2 to
  12 ε, at 7.9 to 9.3 ε).

What would close it: a direction inside the dropped sector chosen clear of
the joined body's edges at the point, or the piece named by its corner
instead of by a direction.

## Closed: the piece is named along the corner's own divider

`fate::inside` takes a divider of either corner that `star::place` put
clear of every edge and plane at the point, where both sectors hold it,
and the sector's middle elsewhere. At the pose above the divider reads
16 ε where the middle read 8.8 ε, and all six ops build
(`a_divider_stands_clear_of_its_partner::a_brick_flush_in_a_box_corner_on_its_edge_builds`,
270° and 21 ε). A corner whose divider was not moved keeps its middle, so
the refusal at 90° and 10.2 to 12 ε is a place to look first if one comes
back.
