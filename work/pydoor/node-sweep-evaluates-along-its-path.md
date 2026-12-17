---
id: node-sweep-evaluates-along-its-path
kind: unit
title: wire_sweep places the path on the profile and builds the chain sweep, named per leg
status: closed
closed: 2026-12-06
opened: 2026-12-05
priority: P1
cost: M
---


**Done when.**
- `wire_sweep` places the path's start frame on the profile: start at the origin, start tangent along +z, and the bend toward `heading` in the profile's plane. It converts the open chain's legs to the section-frame leg list and calls the kernel chain sweep at the lane scalar.
- `names/emit_sweep.rs` gains the path sweep's emitter, with walls by (leg, run), struts and joint rings.
- `Sweep` leaves `NEVER_EVALUATES`, and a corpus document sweeps an L and an S.
- `the-klein-loop-sweep-has-no-document-spelling` is re-checked: klein's loop is two tangent arcs, so its document spelling should now evaluate. Re-scope that row to the out-of-plane scenes.
- The parent `node-sweep-has-no-evaluating-spelling` closes here, which unparks DOORS' `the-viewer-cannot-author-a-sweep`.

**Tier.** Single FULL review on Opus 5.5.

- 2026-12-06 — closed by PR 8577: `wire_sweep` places the path on the profile (start at origin, tangent along +z, its left along `heading`; Ev approved the fixed-frame reading and its DESIGN wording on the PR), converts the chain at the lane scalar, and builds `sweep::path_sweep`, named per leg (`Leg`/`LegJoint`). A corner whose section crosses its axis refuses, naming `fillet(r)`. Full Opus review; fix pass taken. (PYDOOR orchestrator)
