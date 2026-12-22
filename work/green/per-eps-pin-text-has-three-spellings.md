---
id: per-eps-pin-text-has-three-spellings
kind: issue
title: A pin whose stop text differs per eps row has three spellings; one helper in test_utils::pinned_red would serve them
status: open
opened: 2026-12-09
priority: P4
cost: E
---


Found by GREEN's `green/square-rod` review (PR 8845).

## What

A red row whose stop text differs by ε row is pinned in three ways:

- `crates/sweep/tests/near_circular_sections.rs` `pinned_rod_row`: a
  `fn(f64) -> Vec<String>` that spells the stop at the run's ε, handed to
  `test_utils::pinned_red::row` over `EVERY_ROW`;
- `crates/sweep/tests/a_near_right_angle_drum_pair.rs`: an inline
  `test_utils::kernel_limit::at_row(eps, &[1e-12])` choosing `says`
  before the pin;
- `crates/sweep/tests/pocket_ring_steep_ellipse.rs` and
  `crates/sweep/tests/pinch_faces_tessellate.rs` `REFUSES_AT_1E6`: a
  constant `(…, predicate, reading)` compared by hand at one ε, outside
  `pinned_red` altogether.

## The fix

One helper in `test_utils::pinned_red` taking the stop text per ε row
(for instance `row_per_eps(eps, what, says: impl Fn(f64) -> Option<Vec<String>>, f)`,
pinned where it answers `Some`), and the three spellings moved onto it.
Not built in PR 8845.

- 2026-12-20 — `a_near_right_angle_drum_pair.rs`'s spelling is gone:
  SPLICE (`splice/drum-pins`) lifted its 1e-12 pins, and the one pin
  left there (1e-6) passes its `says` inline. Two spellings remain.
