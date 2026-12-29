---
id: a-loft-describes-its-struts-as-chart-images-at-interval-so-a-split-one-stays
kind: issue
title: at Interval a loft describes its struts as chart images, so a split strut stays with no finding where f64 joins it
status: open
opened: 2026-12-24
priority: P1
cost: M
---


(Found on PR 10296, whose first `Interval` row for a split strut could not pass; the cause also named by its reviewer.)

## Witness

`every_split_strut_of_a_barrel_joins_back` (`crates/sweep/tests/a_vertex_beside_a_lofted_wall_joins.rs`), its loft built at `Interval`: the square loft of degree 2 through half-widths 1, 1.2, 1. Split each of the four struts at a quarter and `topo::joinable_vertices` returns none of the four vertices, at ε = 1e-6, 1e-9 and 1e-12. At `f64` it returns all four and they join. So a vertex nobody needs is left with no finding at one scalar, and check 11 passes it.

## Cause

The two scalars state the strut differently. At `f64` it is `Intersection` with a `SharedRow` selector. At `Interval` it is `Chart`, an iso line on one of the two walls. `state_junction` (`crates/sweep/src/loft.rs:1418`) keeps one wall's image where the shared row is not shown; which of its tests fails at `Interval` has not been looked for.

`joinable`'s `locus_of` (`crates/topo/src/boolean/edge_join.rs:857`) takes a `Chart` description only where both sides are one surface, and answers "not joinable" for one between two, before any reading of the pair. So does a loft's own cap rim, which is a `Chart` image at both scalars.

## Fix

Either end would do. The loft states the shared row at `Interval` too, or `joinable` reads a `Chart` image between two surfaces, and refuses by name where it cannot. The second also covers the rims.

## Read 2026-12-26 (nothing run)

Which test fails at `Interval`: likely the contact's class, undecided.
`state_junction` (`crates/sweep/src/loft.rs`) writes the one-wall image on
four refusals only (`ContactTurns`, `NotTransverse`, `RowNotHeld`,
`ContactUndecided`), and passes any other on as the loft's error. The
module docs name the last for this scalar: at `Interval` the class is
certified, and a junction whose contact escalates is held on one wall where
the `f64` loft states a shared row. The build already records which:
`Lofted::one_wall_junctions` pairs each edge with its `OneWall`, so the
witness test can assert it with no new instrument.
The loft end of the fix is the subject of
`a-lofts-junction-is-described-by-what-its-certificate-answers`
(`work/embedsmooth/`), which is parked on three rows and whose census found
valid bodies that always stating the row would refuse. The `joinable` end is
`a-chart-image-between-two-surfaces-is-never-joined` (`work/honejoin/`),
which is not parked and covers the rims too.
