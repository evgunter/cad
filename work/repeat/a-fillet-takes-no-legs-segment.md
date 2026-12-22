---
id: a-fillet-takes-no-legs-segment
kind: unit
title: A fillet takes no leg's segment: the run-out takeover goes from both namers
status: closed
opened: 2026-12-06
priority: P1
cost: M
parent: a-loop-cannot-repeat-inside-a-profile
branch: repeat/a-fillet-takes-no-legs-segment
closed: 2026-12-06
pr: 8642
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

## Closed

2026-12-06, PR 8642.
- **The takeover is gone from both namers.** The walk's `run_out` and the renaming in `Walk::emit` (`path/shape.rs`); the replay's `PendingRunOut`, `rides`, `Core::run_out`, `attribute`'s run-out arm and `Gate::PathRunOutCarrier` (`path.rs`, `gate.rs`). A straight segment after a fillet is the `Leg` of the step that draws it.
- **Role lists.** `RoleList::Fillet` (`fillet`, `arc_fillet`) is `RunIn`, `Arc`; the new `RoleList::AuthoredArrival` (`fillet_arc`, `arc_fillet_arc`) keeps `RunOut`. The replay rows that lower a fused verb through `fillet` or `arc_fillet` now record the fused step (`recorded_as`), which the narrowed lists made visible to `check_role_lists`.
- **Check first, case 2** (`fillet, at(a).angle(θ), fillet`, the second's run in at a `Zero` fit, the first's run out positive): wrong today. The side between was not drawn and the arc was stored from the first fillet's tangent point; the close refused with a deferred `FilletCarrierBelowSceneResolution` charged to the first fillet. Fixed here: the side is drawn as the second fillet's `RunIn` whenever the first's run out leaves it length (`Core::bound_run_out`, `Core::run_in_end`). At a `Zero` fit the run in ends at the second fillet's anchor, so its length is the first run out's, which was decided past the band. Pinned by `path_program::the_side_between_two_fillets_is_the_seconds_run_in`.
- **Check first, case 1** (`fillet, at(p).angle(θ), arc_to(…)`): wrong today the same way (refused at the close with the same misdirected deferred refusal, the arc built from `p` and stored from the tangent point), and so were `tangent_arc_to` and a fused `arc_fillet`/`arc_fillet_arc` there. Refused here at the arc step, at every value, as its own `ArcLegOnBoundArrival` (`order::arc_leg_leaves_no_bound_arrival`; Python tag `arc_leg_on_bound_arrival`), in the walk and the replay alike. The recourse it names is the far-end anchor `.angle(θ).to(p).tangent()` followed by the arc, which builds the same chain. Interim: it retires when Ev rules on `[ev]` PR 8631, as `a-plain-fillet-might-give-way-to-fused-fillet-verbs` records. Pinned by `path_program::an_arc_leg_cannot_leave_a_bound_arrival`.
- **Viewer.** `drew_only_its_leg` reads the close step's emitted span, not the pieces credited to it.
- **Review:** see the PR.
