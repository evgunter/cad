---
id: a-datum-plane-is-picked-only-on-its-rim
kind: issue
title: a datum plane is picked only on the rim of its drawn square: a click inside it says no face or datum is under the cursor
status: open
opened: 2027-01-01
priority: P3
cost: E
---


Found by the daily UX drive of 2027-01-01 (a drawer pull: a 4 mm radius bar swept along a U path, 15 mm legs and a 60 mm span joined by two 10 mm bends; a 6 mm radius boss 5 mm tall on one leg's end, mirrored across a datum at the handle's middle and united with the bar; a 1.6 mm radius hole 10 mm deep in each boss), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `c7662963ec` (its viewer code is unchanged since `1d75033cb6`, the build driven).

## Finding

The mirror needs a plane through the handle's middle, so a datum is
made there (Datum 1) and drawn as a small square with its axes. With the
mirror tool waiting for a plane, a click in the middle of that square
takes nothing, and the top bar says:

> mirror tool: no face or datum under the cursor — no pick taken

A click on the square's rim, about 1 px from its edge, takes it
("mirror plane: Datum 1").

A datum is contested as an outline: its square's segments are measured
against the cursor like a profile's loops
(`crates/viewer/src/pickindex.rs:3747`, `Near::Datum` from a
`Line::Outline`), while `PickedKind::Datum` says it is picked "by its
drawn square" (`pickindex.rs:230`). A square read as a surface would
take a click anywhere inside it, behind any body face nearer the eye.

Filed by the daily UX drive.
