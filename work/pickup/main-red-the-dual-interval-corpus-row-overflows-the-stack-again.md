---
id: main-red-the-dual-interval-corpus-row-overflows-the-stack-again
kind: issue
title: Main red (slow set): editor-core's dual-scalar rows overflow the test thread's stack (the Dual<Interval> corpus row again, and three dual-slot rows)
status: closed
opened: 2026-12-15
priority: P2
closed: 2026-12-15
pr: 9396
---


Filed by ONEROUND's orchestrator on 2026-12-15, from PR 9016's hosted
run 49481043906 (slow set), reproduced on main by the certified-role
lane.

`editor-core`
`m10_di_dual_corpus::dual_interval_evaluates_with_the_interval_value_channel`
(`crates/editor-core/tests/m10_di_dual_corpus.rs:367`, the `die` and
`loft_prism` documents evaluated at `Dual<Interval>`) aborts with
"has overflowed its stack" (SIGABRT, after 17.2 s on the hosted
runner) at the per-PR slow set's settings: the `slow:` job in
`.github/workflows/ci.yml`, opt-level 1 with integration binaries
rewritten to opt-level 0 by `scripts/rustc-test-crates-opt0.sh`.

- On PR 9016's head `693651eac4` the hosted slow set fails this way.
  The slow set selected the row only because that PR edits two doc
  comment lines in its file.
- The certified-role lane ran the row at the slow job's settings
  (that env plus the opt-level-0 wrapper, a fresh target dir per tree):
  PR 9016's head `693651eac4` overflowed at 5.63 s, and its main parent
  `817f348802` at 6.25 s. A plain dev-profile run on main `907fb945c5`
  also overflowed (28.9 s).
- Main's nightly of 2026-12-14 (run 49219902661, `df8b29aa7b`, full
  suite at the default ε) passed the row in 6.2 s. The nightly builds
  at opt-level 2 without the opt-level-0 wrapper
  (`.github/workflows/nightly.yml:603-617`), so it does not run the
  per-PR frames. Whether the row passed at the slow set's settings on
  an older main is unmeasured, so the nightly's pass does not bound
  where the regression entered.

The same symptom was closed on 2026-11-10 by PR 6785
(`work/onecopy/main-red-two-dual-interval-corpus-rows-overflow-the-stack.md`),
so this is a regression of that fix or a deeper path since it.
Not yet measured: which commit brought it back, and which frame grew.

**Three more rows, same symptom** (2026-12-15, the claim-types lane, from
PR 9004's hosted run 49476449457, whose slow set ran 1,591 rows because
its base lags main): `editor-core` `dual_slots_counts::{five_parameters_refuse_at_four_slots_and_bind_at_eight,
slot_i_of_an_eight_slot_build_is_its_one_slot_build_past_the_fourth_slot,
a_prior_under_another_seeding_order_or_length_serves_only_like_slots}`
each abort with a stack overflow (SIGABRT). On main `e31ee4e30`, in a
fresh worktree, the same three overflow identically (0.81 s, 8.39 s,
22.7 s), and the suite's other three rows pass. The suite came with the
dual-slots work of 2026-12-13 (`ef3ee0b5c`). Whether these share a cause
with the corpus row is unmeasured.

## Closed

Closed with PICKUP's `main-red-a-holed-cylinder-walls-interval-trim-overflows-its-stack`, whose Closed section has the measurement. The rows overflow only at the PR job's opt 0. The nightly at opt 2 passes the corpus row on the default stack, and at opt 0 the rows pass at 4 MiB. So the overflow is opt-0 frame size, not depth. The opt-0 test job's threads now get 8 MiB (`scripts/rustc-test-crates-opt0.sh`, THE STACK). Rows here: `m10_di_dual_corpus::dual_interval_evaluates_with_the_interval_value_channel`, `dual_slots_counts::five_parameters_refuse_at_four_slots_and_bind_at_eight`, `dual_slots_counts::slot_i_of_an_eight_slot_build_is_its_one_slot_build_past_the_fourth_slot`, `dual_slots_counts::a_prior_under_another_seeding_order_or_length_serves_only_like_slots`.
