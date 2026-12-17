---
id: the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing
kind: issue
title: The nightly's default-eps full suite is killed at its 105-minute budget and writes no report, so a default-eps slow-set red on main shows nowhere
status: closed
opened: 2026-12-05
closed: 2026-12-06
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

## Closed (2026-12-06, `green/nightly-default-shards`)

Measured from the nightly's own logs. **No hang**, though one row nearly
is one, and **plain growth** on top of it. The suite also has a broken stop.

- **Growth.** The default-ε row summed 18,575 s of test time on 11-26
  (it finished in 78 minutes). On 12-05 it summed at least 22,645 s, with
  2,600 tests unreached at the kill, so the whole row is about 7.5 hours,
  over what four threads get through in 105 minutes. The growth is
  `sweep::all` at the default ε, from PR 7801. That is INSIDE's open P0
  `main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours`,
  and the nightly's numbers are added to it. The 1e-6 row did not grow.
- **The stop never worked.** On every budget hit, 11-26 to 12-05,
  `timeout --signal=INT --kill-after=5m 105m` returned 137 within two
  seconds of the budget, before nextest printed anything. So no leg that
  ran out of time wrote a report. The same nextest version under GNU
  `timeout` stops cleanly (124, junit written), and the runner image is
  now ubuntu-26.04. The budget is now `scripts/budgeted-run.sh`, and on
  the dispatched run it stopped three legs at 105 minutes with 124 and a
  junit report each.
- **Fix.** The default row runs as three `hash:k/3` shards and 1e-12 as
  five. Every leg gets 12 GB of swap and the resource sampler. The cone
  row, `reach_cone_root_lane::every_op_on_a_cone_wall_…`, joins the
  priority list. `[profile.ci]` ends any test at 30 minutes, because at
  the default ε that cone row alone ran 5,932 s unfinished.

Dispatched nightly 47580649805, at `2f4cb3e17c` (three default shards and
four 1e-12 shards, with no 30-minute end yet). The default row reported
all 22,445 tests, 3/3 legs, in `full suite coverage`. The 1e-12 row did
not: two legs hit their budget behind the cone row and the other
PR-7801 runaways, and one lost its runner. The runner losses are filed
on CIW as `the-nightlys-1e-12-legs-lose-their-runner-mid-suite` (P1).
