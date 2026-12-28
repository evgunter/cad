---
id: a-critical-points-value-reads-past-the-band-from-an-upper-bound
kind: issue
title: a critical point's value is decided past the band from an upper bound alone, which costs the sweep cells and loses no node
status: open
priority: P3
cost: E
opened: 2026-12-24
---

`read_point` (`crates/geom-brep/src/ssi/node.rs:505`) decides a critical
point's value by `at.ceiling`, an upper bound in metres on the distance over
the box the operator contracted to. `Zero` read from it is sound. `Positive`
is not a reading of the point: the bound can be past the band while the point
is in it, and more so where the box was still narrowing at the operator's last
round, which `isolate_split` lets through as `Isolated::Past`.

## What it costs

Cells, and at the floor a refusal; no node is lost. `critical::decide`
(`crates/geom-brep/src/pair_section/spline_implicit/sweep/critical.rs:233`)
answers `Point::Open` for it, which claims no cell: the sweep goes on halving,
and each cell must still be excluded, read regular, or decline. The other
readers, through `node::decide`, take it for "not decided a node". Read, not
run, in PR 10279 (closed, not merged) and again by its review; no pose is known where it shows.

## Next

Say `Past` from a lower bound at the box, and `Undecided` or `Unsettled` where
only the upper one is past.
