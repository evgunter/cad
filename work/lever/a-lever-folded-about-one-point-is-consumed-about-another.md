---
id: a-lever-folded-about-one-point-is-consumed-about-another
kind: issue
title: A Lever folded about one point is consumed about another: the lever records no pivot, so a reach read about A and used from B is unbounded by nothing
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Filed by INSIDE's orchestrator from the review of PR 8916 (`inside/ray-window-ball`), style finding S7, confidence unsure.

PR 8916 replaced `topo::solid_contain::selection_reach`, a `Lever` folded from each face's far distance about the query point `q`, with an `ExtentBall`. The ball carries its centre, so a reach read about `q` and consumed about the ray's line origin is answered by `lever_from(origin)` and `range_along(origin, d)`, not by the bare length. A `Lever` records no pivot. Any fold of per-face reaches about one point that is later used as a bound about a different point is therefore unsound by the distance between the two points, and nothing in the type says so.

Candidate sites, not traced:
- the callers of `face_reach_from` in `crates/topo/src/boolean/chord_join.rs` and `crates/topo/src/face_reach.rs`;
- editor-core's `mate::value::selection_reach`.

The sweep PR 8916 ran looked for `.length()` used as geometry, not for this pivot mismatch, so it is blind to this shape. A sweep for this row asks, at each `Lever` fold, about which point it was read and about which point each consumer uses it.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
