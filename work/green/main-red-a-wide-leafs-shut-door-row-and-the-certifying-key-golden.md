---
id: main-red-a-wide-leafs-shut-door-row-and-the-certifying-key-golden
kind: issue
title: Main red: the wide leaf's row finds no undecided pair with the read door shut, and the certification keys' golden moved
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10827
---

Three `editor-core` rows are red on main at `650c963295` (2026-12-24, found by
the lane of PR 10725, which ran main without its change), and in the hosted
`test (app)` of PR 10501 (job 159659594485) at all three ε:

- `a_gather_records_its_gate_once_at_every_taker::a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through`
  (`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs:417`):
  "door shut: the undecided pair stays". With the read door shut the leaf
  now holds no escalation. The row came in with PR 10267.
- `m10_6_ci_rows_interval::the_certifying_filter_moves_the_witness_key_and_the_move_is_goldened`
  (`crates/editor-core/tests/m10_6_ci_rows_interval.rs:939`): the full and
  the certifying keys of `min_clearance_neck` and `plain_distance` moved.
  The row asks for the reason, the verdict rows or the filter, before it is
  blessed.

- `a_gather_records_its_gate_once_at_every_taker::a_slab_sliding_across_an_angles_leg_certifies_past_the_angles_reach`
  (`:652` there), at ε 1e-6 alone: certified 10, refused 6. Four of the six
  run out of leaves on one undecided node and two end on a terminal sliver of
  `SolidPointRead::Edge`, all around the slide where the slab's end is level
  with the angle's point.

All three are red with the same outcome on main `74bb62b0d1` and with PR 10501
on it, and the goldened keys are equal there, so that PR moves none.

**Not traced**: which merge moved either. A narrow PR's CI does not run
`test (app)`, so two PRs that are each green can do it together.

**Narrowed** (SCALAR's orchestrator, 2026-12-24, from the hosted `test (app)`
logs): the golden's row passes on main at `9d5bc579cf2` (18:33Z, job of
18:41Z, 3,821 rows green), and both rows are red on main at `99fa1da82cb`
(18:57Z, job of 19:02Z). In between, two merges touch what the rows read:
PR 10267, with which the wide leaf's row came in and which takes records away
from pairs read apart, and PR 10688, which changes what the read door may
meet. Neither was run alone. The keys read the same at `99fa1da82cb` and on
every main since (`min_clearance_neck full=be8646ae…`), so nothing merged
after it moved them again.

**Done** when each is green on main, with the cause named: for the first,
which reading decides the pair now, and that every member decides it alike.

## Closed (BOXFINISH, PR 10827)

PR 10267 moved both. The keys hash how many candidates a node names, which is a new part of a row; no verdict moved. The leaf in which the shut door leaves a pair undecided is wider now, `[-0.40, -0.30]`. PR 10827 has the reasons in full.
