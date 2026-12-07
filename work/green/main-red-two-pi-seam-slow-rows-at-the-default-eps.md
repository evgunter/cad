---
id: main-red-two-pi-seam-slow-rows-at-the-default-eps
kind: issue
title: main red: two pi_seam slow rows fail at the default eps on main 35edaedac and 6725808b15, so any PR editing their file reds its gate
status: open
opened: 2026-12-07
priority: P1
cost: M
---


Found by HELDRECORDS `rim-wrap` (PR 8688), whose diff edits
`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs` and so runs
that file's slow rows at the gate.

## Measured

Both fail identically on a clean worktree of `origin/main` at
`35edaedac` (local, `cargo nextest run -p sweep --test all`, default ε)
and on PR 8688's gate (`test (kernel)`, slow set), whose diff does not
change what either test reaches:

- `pi_seam_and_kiss_through_the_boolean::a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
  (`pi_seam_and_kiss_through_the_boolean.rs:892`): "k = 0.9, order 0:
  refuses". The union at `k = 0.9` builds in member order 0, where the
  row pins the wall root's escalation. The same row is listed at 1e-6
  in `main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c`.
- `pi_seam_and_kiss_through_the_boolean::the_sphere_capped_tube_turned_within_a_hair_of_aligned`
  (`:1530`): "turned 0.005729577951308232°, tube ∪ cap: builds:
  Err(Escalated { decision: Coincidence(SectorSide, Moot), … margin
  −4.99999974756804e-9 … predicate curve_face_departure })".

The TANG rows that last pinned these
(`a-rim-offset-half-the-zero-band-builds-in-one-member-order-only`,
`a-near-aligned-capped-tube-refuses-by-operand-order`) are closed.

## Done when

Each row is green on main at the default ε, or re-pinned to what main
does with the reason.
