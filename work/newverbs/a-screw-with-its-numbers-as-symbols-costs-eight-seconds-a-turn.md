---
id: a-screw-with-its-numbers-as-symbols-costs-eight-seconds-a-turn
kind: issue
title: A screw built with its numbers as symbols costs about 8 s for each turn, so the coincidence walk takes minutes over a long thread
status: open
opened: 2026-12-24
priority: P1
cost: M
---

The coincidence walk replays a node with every variable a symbol
(`crates/editor-core/src/coincide/replay.rs` `with_replay_session`), and a
screw that a row reads is built again there. Measured on the square-wire
spring of `a_document_sweeps_along_a_screw` (2 mm climb, 4 cores, test
profile, one run each):

| turns | `f64` | `Interval` | `Sym<Interval>` in a replay session |
|---|---|---|---|
| 0.25 | 0.50 s | 0.27 s | 5.5 s |
| 1 | 0.56 s | 0.43 s | 11.8 s |
| 5 | 1.24 s | 1.21 s | 41.4 s |

So about 8 s a turn over a fixed 4 s, where `f64` pays under 0.2 s a turn.
The answers are right. A rod of twenty turns that rests on a block would
hold the `unproven-coincidence` check for minutes, by extension of the
table: that length was not run.

What it spends the time on was not profiled. `[sweep.screw]` says that what
is proved of one turn is proved of all, so the likely place is a net whose
every pole, on every turn, is a symbolic form.

**Done when** a twenty-turn screw is replayed in about the time that a
one-turn one is, or the walk answers a row on a screw without building it.
