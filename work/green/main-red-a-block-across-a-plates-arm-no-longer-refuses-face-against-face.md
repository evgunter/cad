---
id: main-red-a-block-across-a-plates-arm-no-longer-refuses-face-against-face
kind: issue
title: Main red (slow set): a block laid across an L-plate's arm is refused by another finding than the row asks for
status: open
opened: 2026-12-25
priority: P2
cost: E
---

`sweep`'s slow row `cross_solid_apart::a_block_over_a_plates_top_still_refuses` fails on main at `a60072dc71f`, at
the default ε, run alone. Met by BOXFINISH on PR 11208, whose tree fails it alike.

The row lays a block across the arm of an L-shaped plate with a rounded wall, and wants the pair of the block's base
and the plate's top refused as `CensusUndecidable`, a curved face within reach. The census now answers that pair:
`UnrecordedContact`, a `ConformalPatch` of class `Rest`, at margin 0. The body is refused all the same, by that
finding and by others.

**By reading, not bisected:** the two faces do rest on each other, so the new finding looks like the better answer and
the row like the one to change. A likely source is today's work on a rest whose area the region door does not read
(`3c96d65fc63`, `40a0be476e8`).

**Owed.** Say which merge moved it, and whether each of the row's four poses still holds what its doc asks: red where
the reading in the plane drops its edge gaps, a placement, or the side that a face lies on.
