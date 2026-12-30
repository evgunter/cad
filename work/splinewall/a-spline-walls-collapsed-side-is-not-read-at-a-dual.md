---
id: a-spline-walls-collapsed-side-is-not-read-at-a-dual
kind: issue
title: a loft with a collapsed side builds at f64 and refuses at a dual: a dual has no identity channel, so no row of its net reads as one stored point
status: dispatched
opened: 2026-12-24
priority: P1
cost: E
branch: splinewall/dual-pole
---


Found by LOFTMATCH building walls that come to a corner (PR 10577).

## The finding

A spline wall with a collapsed side builds at `f64` and at `Interval`,
and its loft refuses at `Dual<f64>` with
`LoftError::NotFinished`, one finding for each such wall: "a face's
boundary could not be mapped onto its surface: the stored boundary does
not match the face". Underneath it is
`PcurveMintError::LoopDiscontinuity`.

It is not new with corner walls. Run on `loftmatch/point-rim`, v-degree 1:

| loft | `f64` | `Dual<f64>` |
| --- | --- | --- |
| a unit square to itself, lifted | builds | builds |
| the same square turned 0.5 about its corner 0 (a pinned corner) | builds | refuses, 2 findings |
| a triangle to a turned triangle, six walls to corners | builds | refuses, 6 findings |

## Why

- A side is collapsed where its row of control points is one stored point
  (`geom_brep::chart_singularity::one_stored_row`), read by
  `geom_core::bit_identity::one_stored_point`. A dual has no identity
  channel (`bit_identity`'s `dual_has_no_channel`), so the answer there
  is always no.
- A dual's finish gates the base values, but the pcurve rows are
  completed first, at the dual (`AtRestPolicy::leaf`,
  `crates/topo/src/props.rs`, calls `finish::complete`). The joint at the
  collapsed side's vertex jumps along that side, which is allowed only at
  a singular point, and the mint finds none. So the base is never asked.

## What would settle it

A dual's stored points compared by their values: a verdict reads the
value alone (DESIGN `[scalars]`, on a dual), so a row whose values
are one stored point is one point. Or the rows completed on the copy at
the base. The first also has to say what a row means whose values agree
and whose tangents do not: the wall has a corner at this parameter and
not beside it.

`crates/sweep/tests/a_loft_wall_runs_from_a_side_to_a_corner.rs`
(`a_wall_comes_to_a_corner_at_every_scalar`) pins the refusal, so it goes
red when this lands.

## 2026-12-26 — taken by SPLINEWALL, and P1

Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall: an egg (a spline meridian that ends on the axis) builds at `f64`
and refuses its finish at `Dual<f64>`, as a quarter turn and as a full
one, while the same wall clear of the axis finishes at the dual, so
the cause is likely this one (not traced). The egg
has to build at every lane scalar (`the-egg-and-the-elliptic-prism-meet-the-bar`), so
this row blocks it. Moved here from DUALFINISH by `git mv`.

**A loft stores a flat wall as a plane since SECTARMS' `a-lofts-flat-wall-is-stored-as-a-spline`**, so the
third loft of the table builds at a dual, and the row pins the refusal on nets. What is left is a wall that
is a net: a piece of a cone from an arc to a corner, and a twisted wall beside a pinned one.
