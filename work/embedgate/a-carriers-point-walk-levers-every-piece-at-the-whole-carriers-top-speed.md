---
id: a-carriers-point-walk-levers-every-piece-at-the-whole-carriers-top-speed
kind: issue
title: A carrier's point walk levers every piece at the whole carrier's top speed, so a fast stretch elsewhere overcharges every piece (140x on the sliver's ellipse)
status: open
opened: 2026-12-16
priority: P1
cost: M
---


## Finding

`Curve3::point_walk` (`crates/geom/src/curves/on_carrier.rs:592`) takes one speed bound `hi` for the whole walk. It gives every piece `(a, b)` the reach `geom_core::bisect::reach(hi, (a, b))` (`:605`). Every caller passes the whole carrier's top speed:

- `ArcPieces::walk` (`crates/topo/src/splitting/containment.rs:1568`) passes `carrier_speed::speed_range(self.carrier).1`.
- `Curve3::walk_kept` (`crates/geom/src/curves/on_carrier.rs:1095`, walked at `:1111`) passes `speed_range(self).1`. `clear_of` and `clear_by` read through it.
- `Span::pieces_near` (`crates/geom-brep/src/curve_pair/span.rs:638`) passes `self.hi`, which `Span::new` (`:432`) sets to `speed_range(carrier).1`.
- `off_span` (`crates/geom-brep/src/curve_pair/pose/window.rs:388`) passes `span.speeds().1`, that same field.
- `near_pieces` (`crates/geom-brep/src/curve_pair/walk.rs:276`) passes `span.speeds().1` too.

The bound is sound, since no point of the carrier moves faster. But on an ellipse, a spiric or a spline, a piece on a slow stretch is charged at the fastest stretch's speed. So it halves many more times than its own speed needs, and a walk can exhaust `PIECE_BUDGET` where the per-piece bound would settle.
- The tight bound already exists: `carrier_speed::speed_between` (`crates/geom/src/carrier_speed.rs:153`), `window_speed` about a piece's middle.
- `length_hi` (`:179`) already reads it piece by piece, for the same reason.

**Measured on the turned sliver** (`a_rigid_turn_keeps_a_slivers_volume`, `POSES[0]`). The two Opus designers measured this on `embedgate/unlogged-keeps-nothing` during the work-budget fork's reconciliation (`log.md`, 2026-12-16 21:38Z).
- The split's ellipse has a whole-carrier top speed of about 1e5. The pieces walked run at 1 to about 450.
- 46% of `ArcPieces` walks exhausted `PIECE_BUDGET` and folded into "not clear".
- With a per-piece bound (`speed_between` / `window_speed`), none exhausted, the walks took 140× fewer pieces, and the clearance walk's tasks ran 3.2× faster.

A walk that exhausts answers "not clear", so this is a completeness defect: a lever refused because of how the carrier runs elsewhere, not because of anything near the piece. It is also a cost defect, since every walk on a fast-varying carrier pays it.

## What closes it

Every `point_walk` piece is levered at a speed bound for that piece, at the walk itself, so no caller can pass the whole carrier's bound and get the overcharge. Every caller above is audited for its own carrier-wide speed reads: `Span::new`'s `lo` / `hi`, and `span.speeds()`'s readers.

Pins:
- an ellipse arc on its slow stretch settles within the budget, where the whole-carrier bound exhausts it;
- the sliver's `ArcPieces` walks exhaust none.
