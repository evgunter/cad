---
id: a-carriers-point-walk-levers-every-piece-at-the-whole-carriers-top-speed
kind: issue
title: A carrier's point walk levers every piece at the whole carrier's top speed, so a fast stretch elsewhere overcharges every piece (140x on the sliver's ellipse)
status: closed
opened: 2026-12-16
priority: P1
cost: M
pr: 9532
closed: 2026-12-17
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

## The audit (2026-12-17, `embedgate/point-walk-piece-speed`)

**Fixed at the walk itself.**
- `Curve3::point_walk` takes no speed from its caller. It levers each piece at `speed_between` over that piece. All five callers above are on it.
- The curve-pair walk's own pieces (`crates/geom-brep/src/curve_pair/walk.rs`, `Piece::reach`) were the same defect outside `point_walk`. Every piece was levered at `Read::hi`, which is `span.speeds().1`, the whole carrier's.
  - `Piece::reach` now takes the curve and bounds its own run.
  - `window`'s run from a piece's middle to the polished point is metred at `speed_between` over that run.
  - `Read::hi` is gone.
- `topo`'s `ArcPiece` (`crates/topo/src/shell.rs`), the moved-wall reading's halving arc pieces, gave every piece's ball a radius at the stored `speed_range(carrier).1`.
  - It now reads `speed_between` over the piece's own window, and the stored speed is gone.
  - This matters on a spiric. On a spline, `window_speed` is still the whole carrier's bound.
- **Four more walks with the same overcharge**, found in PR 9532's review. Each now reads `speed_between` over its own piece:
  - `topo`'s `boolean/carrier_touch.rs`, `off_face`'s piece ball and `Walk::walk`'s pieces (the stored carrier-wide speed is gone);
  - `boolean/face_reading.rs`, `run_clear_of_boundary`'s ball over its run;
  - `sweep`'s `blend/reach.rs`, `curve_in_core`, which now takes a speed per piece and is fed `speed_between` over each.
- `curve_face::stretch`'s `reach_toward` (`crates/geom-brep/src/curve_face/stretch.rs`) now sizes its first probe step at the run's own top speed, not the carrier's. Every probe lies in the run, so a step is still at most `escalate/4` metres.

**Read and left as they are; none is a piece walk.**
- **A lower bound turning metres into parameters**, where a smaller lower bound is the safe side and no window is known beforehand to bound it over:
  - `curve_face.rs`'s readers at the `speed_range` floor (`:478`, `:495`);
  - `cross.rs` `:1645` and `:1703`;
  - `pose.rs` `:860`, `Margin::metered(overlap, inf)`.
- **A parameter gap metred into metres at the carrier's top speed and decided against the band:**
  - `cross.rs:2064`, `curve_face_cross_order`;
  - `topo`'s `census.rs` `along` (`pm_census_arc_cut_order`);
  - `curve_face.rs`'s `window_gap` / `undecided_over`, which `topo`'s `stretch_reading.rs:254` feeds at `span.speeds().1`.

  A local bound would make these smaller and so harder to decide. **The band question is closed (2026-12-17, PR 9532's review).** A gap metred at a sup is an upper bound on the arc between the two parameters. So it can support "within the band" soundly, but never "apart", which would need a lower bound on the chord.
  - Reviewer B read every such site: `cross.rs:2064`, `census.rs:13573`, `curve_face.rs:462`, `stretch_reading.rs:254`, `span.rs:1065`, `slit.rs:4011`, `emit_topo.rs:4184` and `pair_section.rs:4105`.
  - Each reads only the gap's sign (an order), or concludes near or one point from a `Zero`.
  - None concludes apart or clear from `gap · sup` past the band, so no row is filed.
- **`pose.rs:1440`**: a `Graze`'s `speed` is "the carrier's speed there", which divides `bend` (`:897`). It is a pointwise reading where the carrier-wide sup is used. That is a different question from a piece's reach, and is noted here only.
- **`speed_range` outside the walks:** the remaining readers in `topo` (`census/curved.rs`, `offset_axial.rs`), `step-import`, `sweep`, `editor-core` and `geom-brep` (`certify.rs`, `pair_section.rs`, `chart_singularity.rs`). These are listed by `grep -rn 'speed_range(' crates`, and after the four walks above none of them gives a piece its reach.

## Closed (2026-12-17, PR 9532)

Every piece walk the audit names now levers each piece at its own speed, pinned by `geom/tests/curves/point_walk_piece_speed.rs`. The 79 `arc_held_rows` poses that answered were taken off the refusing list. Nothing of this row stays open.
- The band question is closed above.
- The `pose.rs:1440` graze speed is a pointwise reading, noted in the audit, and not a piece's reach.
