---
id: a-screw-walls-span-is-bounded-again-at-every-tessellation
kind: issue
title: A screw wall's span is bounded again at every tessellation
status: open
opened: 2026-12-26
priority: P3
cost: E
---

## The finding

`geom_brep::patch_bound::chart_sups` holds a spline wall's cell bounds for the
process, so an edit pays only for the walls that it changed. A wall that a
screw sweeps from a curved section does not go through it (one from a straight
section is bounded in closed form, by `mesh::nurbs_cert::straight_grid`):
`mesh::nurbs_cert::screw_cell_bounds`
bounds the wall's one span with `patch_bound::screw_cells`, which forms whole
cells, area and balls included, at every tessellation. It is one span and not
the whole wall, so it costs far less than a held wall did. It was not timed.

## What a fix is

`screw_cells` answers `CellSups` read from the held table under the span's
brackets (`chart_key` takes a net of brackets). One difference to keep or to
decide: `screw_cells` refuses a creased profile, and `chart_sups` admits one
on the rational arm.
