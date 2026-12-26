---
id: a-selection-at-a-dual-refuses-as-uncertified-on-the-certification-lane
kind: issue
title: A loop's winding and a face's material sign are selections, yet a dual refuses them as uncertified: both ride the certification lane
status: open
opened: 2026-12-11
priority: P2
cost: M
---


Filed by `oneround/certified-role`. This is the conflation that unit
removed from a volume's role read, one reading over: a selection read
through the certification lane, so a dual, whose lane
(`AtRestPolicy::QuadLane = geom_core::NoLane`) holds no values,
gets no answer. DL5.3 (geom-core README) takes a selection at a dual
on its value alone, and DL3 gives the finding to the base scalar on
the value channel.

- `topo::loop_winding`, `enclosed_winding` (in its `AtRestPolicy`-generic
  impl): `T::quad_lane().ok_or(Unwound::Uncertified)?`. At a dual every
  planar winding the lane would read is `Unwound::Uncertified`, a
  refusal the base build does not make.
- `topo::props::QuadLaneOf::material_sign`, read by
  `topo::validate::tier3_local_checks_marked`'s `lane_side`
  (`<T as AtRestPolicy>::quad_lane()?`): at a dual a cylinder or sphere
  face whose trims no closed form reads is left exempt.
  `props.rs` is BOXFINISH's, MEASUREDOOR's and TALLY's ground, and
  `validate.rs` BOXFINISH's, MEASUREDOOR's, ONEDOOR's and RESTFRONT's.

The answer is the base's read on the value channel. Like the role
read, it needs the selection's inputs at the base scalar (for the
winding, the loop's steps and carriers; for the material sign, the
face's surface, loops and held points). So it shares the blocker
`a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map`
(BOXFINISH) wherever a value view does not reach them. Not measured:
whether any production dual build reaches either refusal.

## Read 2026-12-26 (nothing run)

The winding half stands. The lane read is now in `Region::of`
(`crates/topo/src/loop_winding/turn.rs`):
`T::quad_lane().ok_or(Unwound::Uncertified)?`, taken only where a side
`is_enclosed`; a loop whose sides all have closed forms asks no lane.
The material-sign half has moved. In `crates/topo/src/validate.rs` the lane's
`QuadLaneOf::material_sign` is skipped at a dual as before, but a face that
nothing has read by then goes on to `spline_trim::chart_side`, which is
generic over `Decide`, takes no lane, and walks spheres and spline charts
alike. What it cannot read goes to `sides_unread`, a list the pass reports
from. So such a face is likely no longer left exempt at a dual. Not traced:
whether `chart_side` answers a cylinder face with an oblique section.
The base-scalar route is used elsewhere now: `ClaimAsked`
(`crates/topo/src/props.rs`) is asked of a `Body<T::Value>` with
`<T::Value as AtRestPolicy>::quad_lane()`.
