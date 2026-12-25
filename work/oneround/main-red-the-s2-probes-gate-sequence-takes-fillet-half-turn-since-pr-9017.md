---
id: main-red-the-s2-probes-gate-sequence-takes-fillet-half-turn-since-pr-9017
kind: issue
title: Main red (k-lint dev-probe): review_s2_probe's pinned gate-sequence tail predates fillet_half_turn (PR 9017)
status: closed
opened: 2026-12-22
priority: P1
closed: 2026-12-23
---

## Finding

Found by ONEROUND main-reds (`oneround/main-reds`), sweeping nightly run 50980679397 (main `3787c9bca9`, 2026-12-22). Nightlies compared: d15 `659e1a5898` (before every ONEROUND merge), d16 `065417abc3`, d19 `819bd42a26`, d20 `3cee88e99a`; d17 and d18 built no suite.

The k-lint dev-probe job runs `profile`'s
`review_s2_probe::gate_sequence_is_data_independent_within_a_class`,
which is red from d20 on. The reading is still data-independent: the
two corners' sequences are equal (`review_s2_probe.rs:98`). What went red
is the pinned tail (`review_s2_probe.rs:102`). It listed each candidate's
block as `fillet_leg_reach` ×2 then `fillet_leg_fit` ×2, and PR 9017
(`oneround/fillet-centre`, merge `7e5ad060d`) put `fillet_half_turn`
between the two pairs, so the last eight entries no longer matched.

## The merge

**PR 9017**: it is the first red night, the predicate is 9017's, and the
first assertion, the invariance one, still holds.

## Closed

Re-pinned in `oneround/main-reds` (PR 9825): the tail is the last ten
entries, two blocks of reach, reach, half turn, fit, fit. Run by
`cargo test -p profile --features probe --test all -- review_s2_probe::`:
1 passed.
