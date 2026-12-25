---
id: the-other-region-arms-read-the-pairs-region-as-its-ball
kind: issue
title: Plane × cylinder, two cylinders and the closed doors read the pair's own region only as its ball, and the table's unheld readers read the operation's
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`), which built C3's per-pair region (`[ev]` PR 10628) and narrowed it to plane × cone's window.

## What

The table hands each surface pair the region its own faces can share as a cover (`topo` `glue::section_door`'s `pair_domains`, `geom_brep::pair_section_over`). Plane × cone reads the cover itself. Every other arm that reads a region (two cylinders, plane × cylinder, the cone pairs, filed apart at `the-cone-pairs-decide-their-apex-where-no-face-holds-it`) and the closed doors listed on the value (`ClosedDoor::on_the_value`) read only its ball (`pair_section.rs` `region_of`, `Reach::ball`), which is no wider than the operation's ball and narrower where the pair's faces meet in less (the ball of a meet is the lesser). C3's rule reads the cover; the ball is today's means for these arms. Two readers outside the table still read the operation's one region: the guard's classifier for a pair the table does not hold (`crates/topo/src/boolean/ops.rs` `pair_verdict`, `sections.region_for`) and the sphere cut-in's second reading (`crates/topo/src/boolean/ops/interior_cuts.rs` `loop_cut_in`, a sphere pair, which reads no region).

## Done when

Each arm reads off the cover the bound it needs (a cylinder pair its window along each axis, as `Reach::Region` already reads for an edge's cover in `replace_face`), and `SectionTable::region_for` serves no reader of a held pair.
