---
id: chart-past-reach-straddle-branch-unguarded-and-respelled
kind: issue
title: The chart's past-reach straddle branch is unguarded and re-spells the conditioning rule
status: open
opened: 2026-12-04
priority: P3
cost: E
---


Found by the delta review of PR 8013 (`formwords/chart-past-rounding-reach`,
head b88e2ad5), after it was judged mergeable; line numbers are at that head.

- **Unguarded branch.** In `past_rounding_reach`
  (`crates/editor-core/src/mate/value.rs:342-348`), mapping
  `ConditioningUndecided` to `None` instead of `PastRoundingReach` leaves
  every mate/datum/chart/pole/reach row green at ε 1e-6 and 1e-12 (450 rows).
  A row placing a pole whose conditioning straddles the reach is missing.
- **The rule re-spelled.** The straddle branch writes the conditioning
  by hand, `2.0 * lever.length().quoted() / chord` (value.rs:343-346), the
  "one conditioning rule" the PR centralises.
- **Duplicated `from`.** The `from` permutation is written out twice,
  in `past_rounding_reach` (value.rs:333-335) and `charted`
  (value.rs:580-582).
- **Two "nearest" names.** The free `nearest` (value.rs:307) sits beside
  `Orientation::nearest(&Mat3)` (`mate/orient.rs:262`), with a
  different meaning.
- **Words.** `PastRoundingReach`'s doc and Say text (`mate.rs:902-905`,
  `972-974`) read "passes, or cannot be decided within". On a straddle,
  the reported `lever` is a midpoint that can sit below `reach`, so the
  text can print a lever under the reach it says it passes.
- **The same words where the refusal is decided** (SCALAR, 2026-12-25).
  `TurnError::IllConditioned { lever, .. }` is made in
  `RigidMotion::least_turn_minted` (`crates/geom-core/src/linalg/rigid_motion.rs`)
  as `2·arm/chord.middle()`, the middle of the scalar's own enclosure. At `Sym`
  the conditioning is decided by the expression, which may be far tighter: with
  a chord that reads 4.11e-9 and an enclosure of [0, 1], at ε 1.37e-12 and an
  arm of 1e-2 m, the refusal is right and says a lever of 0.04 m past a reach
  of 3470 m. The lever is 4.87e6 m. The decision holds the reading that it
  was made on.
