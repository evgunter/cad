---
id: a-circles-height-off-a-plane-is-spelled-twice-beside-the-framed-supports-sinusoid
kind: issue
title: the part reading's exact height of a circle off a plane (A + B cos θ + C sin θ, coefficients dotted first) is a second spelling of framed-support's sinusoid: fold them once both are on main
status: closed
opened: 2026-12-06
closed: 2026-12-12
---


Found by `embed/near-run` (2026-12-06), for its PR 8408.

Two readings of one quantity, the range of `p·cos x + q·sin x` over an
interval of `x` with the coefficients dotted with a direction first:

- `crates/topo/src/clearance/part_distance.rs`, `piece_of`'s arm for a
  circle against a plane: the circle's height off the plane as
  `n·(o − p₀) + r(n·u_ref) cos θ + r(n·v_ref) sin θ`, `cos` and `sin` of
  the whole span enclosed directly. It is the carrier floor that lets a
  posed arc parallel to a plane read its height (the posed revolved
  notch, `revolved_notch_bodies`).
- `embed/framed-support` at `3287fb90fb`,
  `crates/geom/src/surfaces/support.rs`'s `sinusoid`: the same range,
  re-centred on a phase so it holds to rounding over any span.

The second is the tighter of the two and lives in `geom`. Once both are
on main, the part reading's arm reads `sinusoid` (or what it becomes) and
its own spelling goes. Nothing is wrong today: both are enclosures.

**Closed (2026-12-12), by use.** The part reading's own spelling is
gone: a piece's height off a plane is now its cover's support along the
normal (`Curve3::cover_over` then `Cover::range_along`, an arc's harmonic
read through `ArcWindow::extent`, `crates/geom/src/curves/boxes.rs`), from
the distance at its middle (`part_distance.rs`'s `off_flat`).
