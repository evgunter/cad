---
id: circle-frame-structs-re-spell-geom-circle
kind: issue
title: Four topo and sweep structs re-spell geom::Circle's fields: rim_wedge::Rim, surgery::CircleFrame, ring_path::CircleArc, contain::LoopCircle
status: closed
opened: 2026-11-02
closed: 2026-12-24
priority: P1
cost: M
---


Found by the conic-frame unit's shape sweep (`onehome/conic-frame`), which
grepped for types carrying `center`, `axis` and `u_ref` (DESIGN
`[one-way]`: two types carrying the same fields are a sign of a shared
part to name). The unit made `geom::Circle { frame: Frame, radius }`
the one circle and deleted the conic copies its row listed; these four
carry the circle's fields and were outside that list:

- `topo::rim_wedge::Rim` (`crates/topo/src/rim_wedge.rs`):
  `{ center, axis, radius, u_ref }`, exactly `geom::Circle`'s fields, with
  its own angle reading (`locus_param`, `atan2` on the in-plane
  components, `Conic::angle_of`'s). About 87 uses.
- `sweep::blend::surgery::CircleFrame` (`crates/sweep/src/blend/surgery.rs`):
  `{ center, axis, radius, u_ref }` built by `CircleFrame::of(carrier)`
  from a `Curve3::Circle`, "destructured once": a copy of the carrier's
  own `geom::Circle`.
- `topo::ring_path::CircleArc` (`crates/topo/src/ring_path.rs`): a path
  piece `{ centre, axis, radius, u_ref, span }` with its own `v_ref`,
  point and `param` (`on_span_branch` of its `atan2`); a `geom::Circle`
  and a span.
- `topo::contain::LoopCircle` (`crates/topo/src/contain.rs`):
  `{ center, axis, radius }`, no seam; the reading of a loop's circle,
  perhaps legitimately its own (check 9 reads only the centre and the
  radius).

Fix: each holds a `geom::Circle` beside what it adds (a span, a loop
identity) and reads the `Conic` trait; `LoopCircle` decides whether it is
a circle or a narrower reading.

## Slate triage (2026-11-03, ONEHOME cut)

- Moved to ONECOPY (`work/onecopy/`) by `git mv`, id and body unchanged. ONEHOME measured 70 budget points against 35 when its orchestrator ran out of usage; the rows it had not started (no lane, no design fork, no in-flight PR riding them) were cut onto ONECOPY, and what is in flight or staged stayed on ONEHOME.
- Band P1: two implementations of one reading, the class `work/README.md` Priority bands P1. Priced `M`: four structs and about 87 uses of `Rim` to repoint.

## Dispatch (2026-11-03)

- Rides `the-frame-carries-every-placement-reading` (stage 2 of the placement decision) for `CircleFrame`, `CircleArc` and `LoopCircle`. `rim_wedge::Rim` waits on PR 6443 and goes with stage 3 (`analytic-surfaces-spell-their-frame-field-by-field`); this row stays open for it if the unit lands first.

## Closed (2026-12-24, tracker clean-up): merged into `frame-azimuth-waits-on-the-frame-module`

`CircleFrame` and `LoopCircle` are gone, and `ring_path::CircleArc` and `rim_wedge::Rim` each hold a `geom::Circle`, so no struct re-spells its fields. What is left is the angle `rim_wedge.rs` still reads by hand, which that row now lists.
