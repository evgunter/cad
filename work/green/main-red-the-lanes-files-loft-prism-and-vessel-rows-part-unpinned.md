---
id: main-red-the-lanes-files-loft-prism-and-vessel-rows-part-unpinned
kind: issue
title: Main red: the lanes file's loft_prism and vessel rows part at the nominal where their listing says otherwise, and no row held them
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677]
---

Seen by the FULL review of PR 10386 (CONIC's cross-program sitting), and
not re-run by its lane. Two witnesses of `editor-core`'s slow-set
`the_lanes_record_alike_at_the_nominal_interval` are red on main, and no
`work/green` row named them.

- `the_lanes_record_alike_at_the_nominal_interval::loft_prism`, listed
  `None` (no parting owed). It parts at `geom_brep::PcurveInterval::Meter`
  against `geom_brep::SessionBoxRead::Reach`. Red on main and on the
  2026-12-23 nightly. EMBEDSMOOTH's
  `a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677`
  names the same two routes and infers one cause, untraced.
- `the_lanes_record_alike_at_the_nominal_interval::vessel`, listed as
  parting at `geom_brep::SphereFaceRead::CircleOn:Zero:Choice` against
  `geom_brep::SessionBoxRead::Reach:Positive:Choice` (`CAVITY`). It parts
  at `topo::OffsetAxialRead::Alignment:Zero` instead. Red on main since the
  2026-12-23 nightly. Untraced.

The file is in the slow set, so a PR's gate runs it only when it edits the
file (`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`).

## Owed

Each witness traced, and fixed or re-listed at what it owes, citing its
row. Not measured here: the merges that turned them red.
