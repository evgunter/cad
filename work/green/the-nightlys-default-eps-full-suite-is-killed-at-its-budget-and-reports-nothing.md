---
id: the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing
kind: issue
title: The nightly's default-eps full suite is killed at its 105-minute budget and writes no report, so a default-eps slow-set red on main shows nowhere
status: open
opened: 2026-12-05
priority: P1
cost: M
---


## Measured

- Nightly run 47483587819 (2026-12-05, main `98189aee346`), job
  `full suite (eps default, slow set included)`: fails with
  `eps default did not stop at its 105-minute budget and was killed 5
  minutes later, so it wrote no report (full suite coverage names every
  test)`. The only test failures its log holds are the six
  `review_curved` pierces
  (`main-red-review-curved-fails-six-pierces-on-a-germ-plane-classification-invariant`).
- The same was read on 2026-11-29 (nightly run 117, main `2da4980d9`;
  recorded in
  `work/boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main.md`),
  so it is not one slow night.
- What it hides, measured by two lanes that ran `editor-core`'s whole
  suite with the slow set locally (main at `f56fb4e1ea` and at
  `3328470b0b`, 2026-12-05, the same rows by name, about 11 minutes on
  a session box): 20 rows red at the default eps. Two are BOXFINISH's
  P0 (`a-retrying-drives-ladder-closes-no-decision-on-main`), two have
  open rows here (`main-red-sym-9-…`,
  `main-red-dual-corpus-at-rest-census-disagrees-on-loft-prism`), and
  sixteen had no live row when found: `revalue_corpus` ×11, the
  `seat4_verb_lowering` / `seat7_sweep_lowering` /
  `seat8_split_lowering` committed digests, `m10_p_lift::at_sym_a_fixed_box_is_the_build`,
  `m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials`
  and
  `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`.
  BOXFINISH is routing those sixteen (its log, 2026-12-05); this row is
  the instrument, not them.

## What is wrong

The job's budget ends the suite before it reports, and a killed suite
is indistinguishable, in the nightly, from a suite with one known red:
the job is red either way. So the nightly, which is where a slow-set
red caused by a `src` change is supposed to be named with its merge
(`docs/prompts/implementer-discipline.md` §2), names none at the
default eps. Not read: which tests take the time, and whether the
budget, the sharding (the 1e-12 row runs in three shards, this one in
one) or a hung test is the cause; the log's last lines before the kill
say which.

Signed: (BOXFINISH orchestrator)
