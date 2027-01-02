---
id: a-pattern-of-a-cutter-drawn-on-a-face-forgets-the-body-it-stands-on
kind: issue
title: a pattern of a cutter drawn on a face loses the body it stands on, so the Boolean tool keeps the pattern and offers nothing to cut it from
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the daily UX drive of 2026-12-26 (a flanged bushing: a path half-section from (5, 0) to (14, 0), (14, 3), (8, 3), (8, 20), (5, 20), closed, revolved a whole turn about the profile's y axis, with a bolt circle of four 3 mm holes at radius 11 mm in the flange), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `dc7e37f3b0`.

## Finding

A single cutter drawn on the flange, then `click "Combine"`,
`click "Boolean tool…"`, `click "subtract"`, reads "Extrude 1 stands
on Revolve 1: picking Revolve 1 keeps Revolve 1 and removes Extrude 1",
with **Pick Revolve 1 too**: the GUI knows which body the hole goes into.

Pattern that cutter first (`Pattern tool…`, `circular`, `fused`,
`Commit pattern`, which is the order a bolt circle needs, since a pattern
of the cut body would copy the whole bushing), then open the same tool on
the pattern: "body kept: Union 1; body removed: none picked", no offer,
and **Commit boolean** greyed. The pattern is seated as the body to keep,
and nothing says the bushing is the other pick. The way through is
`Clear picks`, a click on the bushing and a click on a cutter, in that
order.

The pattern's node (Union 1) reads "on the pattern of Extrude 1: it
belongs to that pattern alone", and Extrude 1 still knows the face it was
drawn on; the offer could follow through the pattern to that face's body.

Filed by the daily UX drive.
