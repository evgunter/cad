---
id: the-chord-to-running-coordinate-map-is-spelled-twice
kind: issue
title: the importer maps a chord's arc length to a wall's running coordinate at two sites, and only one holds it to the wall's ends
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by CURVE's `curve/greville` (PR 11505), looking for other homes of
the affine map that its linear-precision hull is read against.

A straight iso is carried as a line on its arc length, and its parameter
there is `from + (to − from)·t/len`. Two sites spell that:

- `crates/step-import/src/build.rs`, `Running::Chord` in `IsoMap::image`,
  which holds a value one unit of the last place past an end to that end;
- `crates/step-import/src/knot_split.rs`, the `to_w` closure, which writes
  `w0 + t / chord · (w1 − w0)` and holds nothing, though its comment says
  that a crossing at the line's ends is exact under any timing.

`t / chord` is 1 at `t = chord`, but `w0 + (w1 − w0)` need not be `w1`
in `f64`, and `t` is a crossing's computed parameter. Not measured on a
file: what an end missed by a unit of the last place costs is not known.

Done when one function carries the map, both sites read it, and a row
pins where it lands at both ends.
