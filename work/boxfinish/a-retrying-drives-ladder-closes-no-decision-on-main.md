---
id: a-retrying-drives-ladder-closes-no-decision-on-main
kind: issue
title: main red: the symbolic-scalar key rows' retrying drive closes no decision (retried 0), so both slow rows panic 'the ladder closed a decision'
status: open
priority: P0
cost: M
opened: 2026-11-29
---



## Measured

`crates/editor-core/tests/a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs`
(slow set):

- `one_key_one_result_across_leaves_in_a_drive_that_retries` panics at
  its `assert!(read.retried > 0, "the ladder closed a decision")`,
  printing `retrying: 52 keys, 38 repeats, retried 0, registrations 1116`.
- `two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without`
  panics `the ladder closed a decision in the retrying drive` on the
  same read.

Reproduced alone on a clean `origin/main` worktree at `20dc54cd7`
(2026-11-29, local debug build), so it does not come from the branch
that found it (PR 7865). The latest nightly (run 117, main `2da4980d9`)
cannot show it: its default-eps full suite was killed at budget with no
report.

The fixture, `retrying(tol)`, is
`m10_7_r2_probes_interval::bracket(10·ε)`, documented as "a document
whose replays run the retry ladder". Its replays now close no decision
on the ladder, so the rows' premise no longer holds: either the
fixture stopped reaching a retried decision, or the ladder stopped
counting it. Recent commits on the file: `15c20abc4`, `cd7c91c10`.
