---
id: the-reach-at-a-duals-slot-reads-a-fixed-depth-red-at-1e-6-and-the-least-eps
kind: issue
title: The reach-at-a-dual row's slot depth is a fixed length, red at 1e-6 and the least ε since PR 10894
status: open
opened: 2026-12-25
priority: P2
cost: E
---


## What

`sweep::all review_reach_on_values::every_way_the_reach_ends_at_a_dual_is_its_bases`
(`crates/sweep/tests/review_reach_on_values.rs:210`) fails at ε 1e-6 and at the
least ε (1.37e-12), and passes at 1e-9. `Slot(0.8721320343559642, 0.9121320353559642)`
at 0.3 wants "in band" and is decided instead:

- at 1e-6, `FaceClearance` with margin `-1.697197696221009e-5` against the band
  `(1e-6, 1e-5)`; `Bored` at 0.3 also wants "spent" and gets a `FaceClearance`;
- at the least ε, `FaceClearance` and `RingClearance` with margin `-1.414e-9`.

The slot's depths are fixed lengths, which sit in the band at 1e-9 alone. It has
been red at both rows since PR 10894 (SCALAR, a place enters as a place) landed
it: run locally at that merge `62b8bc499ba` it fails at 1e-6 and at the least ε
with the same readings as on main `9553aac6b8`. Pinned red at 1e-6 and the least
ε at main's reading (`:210`), on GREEN's
`main-red-every-way-the-reach-ends-at-a-dual-is-red-at-1e-6-and-the-least-eps`.
`two-blend-reach-rows-are-red-at-an-eps-of-1e-6` (P4) holds two other rows that
look red for the same reason.

## Fix

State the slot's depth in ε, so that it sits in the band at every row, then
unpin. Or, if the decided answers at 1e-6 and the least ε are right, let the row
want them there.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact \
      review_reach_on_values::every_way_the_reach_ends_at_a_dual_is_its_bases
