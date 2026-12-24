---
id: main-red-each-arc-verbs-slab-over-a-box-reads-three-rows-off-their-pinned-stages
kind: issue
title: Main red: each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage reads three rows (split circle, bulge cw, fillet) off their pinned stages
status: closed
opened: 2026-12-11
closed: 2026-12-24
---


**Found by** ONEROUND's `oneround/box-certify-ask` (PR 7272) running the
slow set its diff selects, 2026-12-11. `sweep`'s
`a_sweep_keeps_the_frame_it_is_handed::each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`
(`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs:1359`, a
slow-set row, about 205 s) is red on clean `origin/main` at `c87e3da600`
(local run, default ε, CI's opt-levels), with the same three rows as on
the PR's tree, with the PR's box ask on and off:

- `split circle ±1e-6`: pinned door `MappedSource`, got door
  `DescriptionUncertified` → `Escalated { check: ChartResidual, .. }`;
- `bulge cw ±1.5625e-11`: pinned door `MappedSource`, got `finished`;
- `fillet ±1e-6`: pinned validation `gate: CarrierLineCircle`, got
  validation `Escalated { gate: LineSpan, .. }`.

The table is the `STAGES` pins beside the test (from line 1276). Not
bisected: the row is in the slow set, so only the nightly and a PR that
edits its file run it. PR 7272 edits that file and leaves this row as
main has it.

## Closed (2026-12-24, tracker clean-up): fixed

`STAGES` in `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs` is re-pinned at the stages these rows report, and its doc names PR 8960 as the cause. The two rows on this test close together.
