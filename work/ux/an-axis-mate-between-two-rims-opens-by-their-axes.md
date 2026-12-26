---
id: an-axis-mate-between-two-rims-opens-by-their-axes
kind: issue
title: an axis mate between two rims opens by which way their axes run, so a bolt may land head down
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

An axis mate opens `same`: the two axes run one way. A rim's axis runs the
way its edge was made, which a person cannot see and has no reason to
know. So the rim under a bolt's head, mated to the rim of a hole as axes,
may stand the bolt head down, by how the bolt was modelled.

A pivot mate opens by the flat face that each rim bounds, set against each
other (`MateRow::faces_meet` in `crates/viewer/src/placement.rs`, by
`pncad::select::edge_facing`; PR 11086).

## Why the axis mate does not take the same rule

An axis mate leaves the slide, so it does not bring the two rims together.
Two rims picked only to make parts coaxial, the top of each, would open
turned end for end under that rule, where today neither part turns. What
an axis mate should open in is the least turn, or a question of its own.

## Read 2026-12-26 (nothing run)

When does the finding hold? For the first live mate of a placement, or one whose direction no mate
before it fixes: `opening_senses` (`crates/viewer/src/placement.rs`) gives a later row with no sense
given the sense that agrees with an earlier one (`Asked::agreeing`), and a struck landed mate counts
after those. It starts at the second row, so the first row always opens by its kind.
Where does its kind's sense come from? `MateRow::flip` takes `opens`, then `faces_meet`, then
`opens_turned(kind)`, which is `same` for an axis. A least turn would be answered per row as
`opening_senses` answers, through `PlacementProposal::opens`; the first row is the one it would add.
