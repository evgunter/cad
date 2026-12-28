---
id: newell-plane-squares-its-normal-and-reference-undecided
kind: issue
title: newell_plane squares its normal and seam with no decision: collinear points read as a poisoned plane, not a typed refusal
status: open
opened: 2026-12-01
priority: P2
cost: C
refs: [curve3-circle-squares-its-callers-frame]
---

## What

`geom_brep::newell_plane` (`crates/geom-brep/src/newell.rs:282`, its `certified`) normalizes its Newell cross-sum and its seam's part square to it with no decision, then states the plane through `Frame::new`. Collinear or coincident points sum to a zero normal. The frame is then NaN, and the certification's residual decisions escalate on a poisoned margin (`NewellError::Escalated`), where the input has a decided cause: no plane through the points. A seam along the normal does the same.

It is the one production `Frame::new` the frame-mint narrowing (`onehome/narrow-frame-mints`) found that no decision covers. It stands there under an `#[expect(clippy::disallowed_methods)]` naming this row. Its production callers are none today: `topo::held` and `topo::test_support_fixtures` are test code.

## Shape

The normal decided (`UnitVec3::new(normal_sum, "newell_plane_normal", band)`), and the seam's part square to it decided after it. Each degenerate cause becomes a typed `NewellError` arm (no plane: collinear points; no seam: a seam along the normal), and an escalation stays `Escalated`. The frame is then stated with `Frame::of_motion(&RigidMotion::squared_about(..))`, and the `#[expect]` goes. Each arm gets a row with a degenerate input and a mutant.

## Merged from `newell-plane-normalizes-without-minting-the-unit-witness` (2026-12-24, tracker clean-up)

`Vec3::normalize` can retire once its other undeciding caller goes too: `step-import`'s `recognize` (`recognize-normalizes-without-a-length-decision-and-cannot-mint-the-witness`). At `newell_plane`, about 460 measured calls all had `|N|²` decided positive, so no body is known to reach the poisoned plane.

## Read 2026-12-26 (nothing run)

Still so: `newell_plane` (`crates/geom-brep/src/newell.rs`) calls
`normal_sum.normalize()`, then normalizes the seam's part square to it, then
`geom::Frame::new`. By grep over `crates/`, its callers are still tests and
fixtures only: `topo`'s `held.rs` (inside its `#[cfg(test)]` module),
`near_run_bodies/rows.rs`, `test_support_fixtures.rs`, and files under
`crates/topo/tests` and `crates/sweep/tests`. The mentions in `mesh`'s
`planar.rs` and `step-import`'s `recognize.rs` are comments. So no user's
body reaches the poisoned plane through this door today.
