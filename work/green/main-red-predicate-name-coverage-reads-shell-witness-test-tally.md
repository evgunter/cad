---
id: main-red-predicate-name-coverage-reads-shell-witness-test-tally
kind: issue
title: Main red: predicate_name_coverage reads shell_witness.rs's test_tally as a predicate no crate decides
status: closed
opened: 2026-11-30
priority: P1
closed: 2026-12-02
pr: 8086
---


Seen by `oneround/reach-from-the-read-point` (PR 7661) on its merge with `main` at `812374b83a`.

`test-utils` `predicate_name_coverage::every_deciding_crate_runs_a_roster_and_every_referenced_name_is_decided` fails with:

> `crates/topo/src/boolean/shell_witness.rs:572: test_tally — a predicate literal no crate decides: spell it as the door does, route it through the door's const, or, in test code, mark a deliberate negative // UNDECIDED-NAME: <why> on the line above`

The branch does not touch `shell_witness.rs` or the coverage test, and the test is a source scan, so it reads the same on `main`. It was not re-run on a clean `main`. No open row named it (`grep -rl test_tally work`).

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

`crates/topo/src/boolean/shell_witness.rs`'s `test_tally` is a
hand-built escalation inside the unit test
`a_refusal_about_one_witness_lets_the_next_decide`, a deliberate
negative. It now carries the census's own marker on the line above,
`// UNDECIDED-NAME: a hand-built escalation the tally passes over`. Not
held. The row's other literal, `on_surface_circle_frame`, is GREEN's
`main-red-the-shallow-arc-grid-census-and-a-predicate-literal-on-f6c5a0733d`.
