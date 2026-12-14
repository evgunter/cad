---
id: the-edge-certifying-entries-are-four-near-equal-bodies
kind: issue
title: The edge's certifying entries are four near-equal bodies over one mint and one engine
status: open
opened: 2026-12-13
priority: P3
parent: the-edge-door-folds-into-the-certify-bridge
cost: M
---



Filed by the edge-door unit's fix pass (PR 9142, first review's item 9).
In `crates/geom-brep/src/certify.rs` four entries each run
`MintedEdge::of` and then `run_checks`:

- `EdgeCurve::attach`, through the certify half `EdgeChecks`, with
  `NurbsLane::certified()`;
- `EdgeCurve::certify_stated` (and `certify` over it), with the caller's
  lane;
- `EdgeCurve::reattach`, through the half `AtRest`, whose `run` forwards
  to `recertify_stated` with `NurbsLane::certified()`;
- `EdgeCurve::recertify_stated` (and `recertify` over it), with the
  caller's lane, minting `restated_spec()`.

They differ only in the lane argument and in how the record is held. The
lane has one constructor (`NurbsLane::certified`), so the argument
chooses nothing. The fold is to drop it from `certify` / `certify_stated`
/ `recertify` / `recertify_stated`, so that each certifying entry is the
bridge's half run at a certifying scalar. About 180 call sites name
`EdgeCurve::certify` (mostly test rows), so the fold is not small, and the
unit did not do it.
