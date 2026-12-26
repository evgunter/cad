---
id: offset-derive-net-folds-drop-a-poisoned-control-point
kind: issue
title: offset_derive folds a wall's or carrier's control net with f64::max, which drops a poisoned point and answers a short finite bound
status: closed
opened: 2026-10-10
closed: 2026-12-24
priority: P3
cost: E
---


## What

Two folds in `crates/topo/src/offset_derive.rs` take a bound over a
control net with the INHERENT `f64::max`, which is IEEE `maxNum`: a
NaN operand is dropped and the other returned. `geom_core::Real::max`
exists precisely because of this (its docs: `maxNum` "would silently
launder a poisoned value"), but on a concrete `f64` receiver the
inherent method wins.

- The spline section lane's window (`level_row`'s `None` arm in the
  fn that calls it, ~:618-622): `wall.control().iter().map(|p|
  p.distance(origin)).fold(0.0, f64::max)` — a wall net with a
  poisoned point answers the half-extent of its finite points, so the
  `SsiDomain` it builds can be short of the net it claims to hold.
  `level_row` reads every point through `zero(...)?` only until its
  first non-level column breaks the walk, so it does not screen the
  whole net first.
- `polynomial_speed` (~:810-818): `sup = sup.max((ctl[i+1] -
  ctl[i]).norm() * p / dt)` on `f64` — a poisoned control point's
  segments vanish from the sup, and the "speed bound" comes back finite
  and short.

Neither is reproduced: tier-3 check 1 refuses a poisoned or infinite
net at rest (`PoisonedSurfaceDescription`), and whether a poisoned net
can reach either fold mid-operation was not traced. The fix shape is
either a `net_state()` / finiteness screen ahead of each fold, or
`Real::max` spelled as such (`<f64 as Real>::max`), so the NaN
carries into the bound and the consumer refuses on it.

Found by PIPE's S350 sweep (min/max folds over a control net in
`crates/topo/src` and `crates/mesh/src`). `offset_derive.rs` is on no
program's `paths:`; SHELL wrote its section lane (`shell:` commits), so
it is filed here.

## `polynomial_speed` is gone (NURBS, 2026-10-12)

`nurbs/one-rational-speed-bound` replaces `offset_derive.rs`'s
`polynomial_speed` with `certified_speed`, an `Interval` read of
`NurbsCurve3::speed_upper_bound` (`geom_core::spline::rational_speed_sup`).
Its fold is `Real::max`, NaN-propagating, so a poisoned control point
poisons the bound instead of dropping out of it. The `level_row` half
of this row is untouched.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).

## Closed (2026-12-24, tracker clean-up): fixed

Both folds are gone. `net_reach_from` builds the net's cover with
`Cover::net`, and a control point that is no number refuses as
`SsiError::OperandNotFinite`, naming the point.
