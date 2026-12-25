---
id: main-red-the-composed-dies-lanes-part-at-a-sphere-faces-loop-area
kind: issue
title: Main red: the composed die's two lanes part at a sphere face's loop area
status: open
opened: 2026-12-25
priority: P1
cost: M
---

`the_lanes_record_alike_at_the_nominal_interval::die_composed` (`editor-core`,
slow set, default ε) fails on main at `da1eed6f35`:

- `f64` records `geom_brep::SphereFaceRead::LoopArea:Positive:Check`
  (`crates/geom-brep/src/props/curved.rs:4922`) where the box lane records
  `topo::SideAtInfinityRead::Side:Positive:Check`;
- the row lists no difference.

It passes on main at `7081a98137` with PR 11078's change on top, and that
change on `da1eed6f35` fails with the same difference as main alone. So it
came between the two. **Read, not run:** of the merges between them, PR 10193
(`ecf6893136`) is the one whose diff touches `LoopArea`, and its body says
that the slow set was run for sphere rows and not for `editor-core`.

Met by PR 11078, which times the lane-parity rows.

PR 10193's merge is shown, by runs on both of its sides, to have turned
another slow row at the same read:
`main-red-a-cubes-corner-spheres-area-is-no-number-at-interval-so-its-fillet-refuses`.
