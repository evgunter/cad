---
id: main-red-the-s2-probes-gate-sequence-takes-fillet-half-turn-since-pr-9017
kind: issue
title: Main red (k-lint dev-probe): review_s2_probe's gate sequence is no longer data-independent within a class since PR 9017
status: open
opened: 2026-12-22
priority: P1
---


## Finding

Found by ONEROUND main-reds (`oneround/main-reds`), sweeping nightly run 50980679397 (main `3787c9bca9`, 2026-12-22). Nightlies compared: d15 `659e1a5898` (before every ONEROUND merge), d16 `065417abc3`, d19 `819bd42a26`, d20 `3cee88e99a`; d17 and d18 built no suite.

The k-lint dev-probe job runs `profile`'s
`review_s2_probe::gate_sequence_is_data_independent_within_a_class`,
which is red from d20 on. The sequence it reads now holds
`fillet_half_turn`, which PR 9017 (`oneround/fillet-centre`, merge
`7e5ad060d`) introduced.

## The merge

**PR 9017**, high confidence: it is the first red night, the predicate
is 9017's, and 9017 edited the test file as well. Whether the gate
sequence should admit the new predicate or the reading should not take it
data-dependently is the owner's call.

## Reproduce

The k-lint dev-probe job of `.github/workflows/nightly.yml`, at the
probe scalar.
