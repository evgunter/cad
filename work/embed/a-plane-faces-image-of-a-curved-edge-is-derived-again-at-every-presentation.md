---
id: a-plane-faces-image-of-a-curved-edge-is-derived-again-at-every-presentation
kind: issue
title: A plane face's chart image of a curved edge is derived again at every presentation, so its readings are held by nothing
status: closed
closed: 2026-12-23
branch: embedgate/held-plane-images
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

A plane stores no row, so `chart_curve` (`crates/topo/src/injective.rs`)
derives its image of a curved edge through `plane_curve`, for each
presentation of each cell. The `ChartCurve` it makes is new each time, so
what it holds (`geom_brep::HeldRow`: the readings over the edge's
`PIECES` pieces) is dropped with it, and a spline edge's net is
restricted again for every cell.

A curved face's rows are held for the whole question, and its edges'
covers too. Measured on main with those in place (2026-12-23, default ε,
`f64`):

- a rod through a donut (`germ_torus_rods`, seed `0x2c1dca6e366f5ef6`,
  rod 0, `A ∖ B`): 67% of the walk's samples are under `present_plane`,
  and 62% in restricting nets;
- a cube with one spline edge
  (`one_question_restricts_once_rows::a_cube_with_a_spline_edge_is_asked_off_one_reading_of_it`):
  32,600 restrictions for 17 certificates, against 53,040 with nothing held.

## What would close it

The image depends on the plane, the edge and the band, all fixed for a
question, so it can be derived once a rim: a cell on `Rim`, filled on
first read. A posed face's rims are a sphere's (`poses_of`), so a plane's
rim meets one surface. About thirty of the rows' `Rim` literals name every
field and would each gain one. The cube row's bound comes down with it.

## Resolution (EMBEDGATE, 2026-12-23)

A plane face's rim derives its image of the edge when a cell first reads
it and keeps it (`injective::PlaneImage`, on `Rim`) with what it was
derived from: the carrier, its span, whether the edge closes, the plane
and the band. Asked of anything else it is derived afresh. The cube row
takes 13,400 restrictions where it took 32,600 (10,848 since the walk
keeps its presentations, `a-cells-presentation-is-read-again-for-every-pair-it-joins`).

Measured on 19 slow `sweep` tests of the at-rest gate, one run each,
three at a time (`embedgate/gate-with-held-readings-trace` at `faa7f4004a`, `RW_ROW=1`,
a prototype that kept the same image for the same time, before it held
what it is of): 407 s to 333 s. On 15 of them, compared pair by pair,
every one of 3,391 face pairs took the same cells to the same ends and
depths. They count 2% fewer decisions: deriving the image takes some, and
they were counted again each time.
