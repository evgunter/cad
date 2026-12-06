---
id: a-fillet-takes-no-legs-segment
kind: unit
title: A fillet takes no leg's segment: the run-out takeover goes from both namers
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
parent: a-loop-cannot-repeat-inside-a-profile

branch: repeat/a-fillet-takes-no-legs-segment
---

Unit 1 of the one-namer build ruled on `[ev]` PR 8600. The rule is in `crates/editor-core/src/names/README.md` N1, "One namer: the walk's schedule". The PR body's round-3 summary and the designers' reports are the spec's background.

## What changes
- **The run-out takeover goes from both namers.** In the walk: `Walk::run_out` and the renaming in `Walk::emit` (`crates/profile/src/path/shape.rs`). In the replay: `Core::run_out`, `PendingRunOut::rides`, `Gate::PathRunOutCarrier` (`crates/profile/src/gate.rs`) and `attribute`'s run-out arm (`crates/profile/src/path.rs`).
- **A straight segment after a fillet is the `Leg` of the step that draws it.** A side that only binders bound, between two fillets, is the next fillet's `RunIn`.
- **The role list narrows** (`structure.rs` `RoleList`): `fillet` and `arc_fillet` lose `RunOut`. Only `fillet_arc` and `arc_fillet_arc` keep it.
- **The viewer's `drew_only_its_leg`** (`crates/viewer/src/sketch.rs` ~1980) stops reading "the close's leg was taken".

## Check first (two possible live defects, both unverified)
1. `fillet(r), at(p).angle(θ), arc_to(…)`: the arc is built from `p` but stored from the fillet's end (`path/family.rs:1516-1528`). Without the takeover, no piece owns the straight between them. Either the lattice refuses this order, or that straight is a scheduled piece; report which.
2. `fillet, at(a).angle(θ), fillet`, where the second fillet's run in fits `Zero` and the first's run out is positive. The arc may be built from `a` but set leaving the first fillet's tangent point (`path.rs` 5272-5274, 5315). Write the fixture. If it is wrong today, fix it here or file it on PROFILE.

## Done when
- The fixtures above pass, or each case is refused with a typed fault.
- Every piece name that moves is listed in the PR, and the goldens that move are re-blessed, with what moved said.
- `chain_shape_random` is still green, since both namers still exist here.

## Rows and ground
- Ground: `crates/profile` (PROFILE's) and `names/` (persist ground, since saved selections' names move): announce before landing.
- Review: **single FULL**.
- Closes `work/profile/run-out-riding-misreads-its-own-carrier-far-from-the-origin-at-tight-eps.md`.
