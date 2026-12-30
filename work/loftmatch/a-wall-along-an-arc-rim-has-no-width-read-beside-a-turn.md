---
id: a-wall-along-an-arc-rim-has-no-width-read-beside-a-turn
kind: issue
title: How far a wall leaves an edge is not read along an arc rim, so a pair there refuses leans of a few bands that part it by nothing
status: open
opened: 2026-12-30
priority: P4
cost: E
---


What is left of `work/loftmatch/a-wall-of-several-spans-has-no-width-read-beside-a-turn.md`.

`reach_over` (`crates/geom-brep/src/contact/change.rs`) bounds how far a wall
goes from an edge by its net's rows over each knot span the stretch enters. It
answers `None` where the edge is an arc rim of the wall, whose parameter along the
row is no affine map of the edge's (`Run::Arc`). Such a pair is asked for its lean at the
crease's reach alone, and refuses one between ε and ten times it, however narrow the
wall is there. No body has shown it.

`PosedRow::place` has the map, so the same bound holds between the two places it
gives.
