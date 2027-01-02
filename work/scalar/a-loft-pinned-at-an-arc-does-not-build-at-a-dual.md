---
id: a-loft-pinned-at-an-arc-does-not-build-at-a-dual
kind: issue
title: A loft whose sections pin an arc's corner or joint builds at f64 and refuses at a Dual
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**What happens.** The half disc of `crates/sweep/tests/pinned_corners_build.rs`
(`dee`), lofted to itself turned 0.4 about the tangent at its apex, v-degree 1,
builds at `f64` and at `Sym<f64>`. `sweep::loft_body::<Dual64>` of the same
sections and placements refuses at the default ε: `NotFinished`, "a face's
boundary could not be mapped onto its surface: the boundary is undecided",
twice, one for each quarter wall. The construction's rows stop on
`topo::PcurveJointRead::Continuity`, a gap bounded by `[0, 0.0248]`.

Measured 2026-12-26 with the walls as main builds them (finding 1) and as
`embedsmooth/pinned-neighbours` builds them (finding 2, short of the finish),
so it is older than that branch.

**Likely cause, not shown.** A collapsed side is read by the stored points'
bits (`geom_brep::chart_singularity::one_stored_row`, over
`geom_core::bit_identity::one_stored_point`), and a dual has no bit channel
(`dual_has_no_channel`). So no wall has a collapsed side at a dual, and its
boundary's joint at the corner is asked to be continuous in the chart, where
it jumps. If that is it, a loft of straight sections with a pinned corner
refuses alike. That was not run.

**A second thing to look at with it.** `skin_with` passes a shared point
through the solve by the same reading, so at v-degree 2 and up a dual build
would solve a point that its base passes through, and part from its base's
bits there.
