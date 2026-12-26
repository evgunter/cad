---
id: loft-doors-take-a-non-finite-placement
kind: issue
title: loft_geometry and loft_parameters take a non-finite placement unchecked
status: closed
opened: 2026-10-06
priority: P4
cost: E
closed: 2026-12-26
pr: 11335
branch: loftmatch/door-refusals
---


Found by PR 4186's review (2026-10-06).

Nothing in `crates/sweep/src/skin.rs` `validate_loft` or the profile
door refuses a non-finite placement, so with the stacking fold run
first (`crates/sweep/src/loft.rs` `build`) a placement with an
infinite z component reaches `stacking_fold` and refuses
`LoftError::ReversedStacking`, whose recourse is "reorder the
sections": false, since no order of the sections fixes it. A NaN
component escalates as `StackingEscalated`, a "too close to call" about
a value that is not a number. A non-finite placement is an input
fault, and it wants its own refusal at the door, before any decision
reads it (the same holds for `loft_geometry`, `loft_parameters` and
`sweep_geometry`, which take placements too).

**2026-12-24 (tracker clean-up):** The loft and sweep bodies are fixed: `loft.rs`'s `build` refuses `LoftError::PlacementNotFinite` before the stacking door, and a path's station refuses `SkinError::StationNotFinite`. What is left is `loft_geometry` and `loft_parameters`, the read-back doors, which still take a non-finite placement unchecked.

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.

## Closed

PR 11335. The two read-back doors already refused, through
`ProfileError::PlaneNotFinite` on each section's validation. The body door had
a second refusal for the same fact, `LoftError::PlacementNotFinite`, which is
gone: all three say `SkinError::Section` over `PlaneNotFinite`. The path
sweep's three doors blamed station 1 for a start plane that is not finite, and
now refuse it as the profile's (`SkinError::Profile`). One test holds the six
(`a_placement_that_is_not_finite_refuses_alike_at_every_door`).
