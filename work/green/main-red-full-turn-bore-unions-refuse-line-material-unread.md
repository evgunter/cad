---
id: main-red-full-turn-bore-unions-refuse-line-material-unread
kind: issue
title: Main red (slow set): a full-turn bore and its shaft refuse their union, LineMaterialUnread
status: open
opened: 2026-12-26
---

Six rows are red on clean main `520274d0ec5` (hosted, slow set, ε 1e-9; run 51973129117), each on a
union of a collar and the shaft in its bore, refused
`LineMaterialUnread { a_vertex, b_vertex, why: Unplaced }`:

- `sweep::all rest_mate_every_op::full_turn_bore_unions_are_the_closed_form`
  (`crates/sweep/tests/rest_mate_every_op.rs:122`: r 0.5, length 1, flush,
  azimuth 0, pose 1.1 about (1, 2, 3));
- `sweep::all full_turn_bore_mate::` (`crates/sweep/tests/full_turn_bore_mate.rs:111`)
  `a_shaft_on_the_bores_seam_unions`, `a_shaft_off_the_bores_seam_unions`,
  `a_shaft_a_quarter_turn_off_the_bores_seam_unions`,
  `a_bore_split_on_its_own_carrier_unions_at_the_seam_azimuth` and
  `a_bore_split_on_its_own_carrier_unions_off_the_seam_at_every_span`, flush
  and turned 0.7 about x through (1/4, −1/2, 1/8).

Which merge turned them is not traced. `rest_mate_every_op`'s was red at
`1f77748d956` too.
