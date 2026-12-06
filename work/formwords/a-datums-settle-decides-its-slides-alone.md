---
id: a-datums-settle-decides-its-slides-alone
kind: issue
title: A datum's settle decides its slides' span, independence and read-slide verdicts alone, over its own bundle's arm, not at its readers
status: open
opened: 2026-11-30
priority: P2
cost: M
---


`[placement.datums]` says a datum decides nothing alone: it mints its turn
deciding only its pole over the session box, and each reader decides the
turn where it uses it. PR 7922 builds that for the pole and the
conditioning (`DatumChart`, `Pending` in `crates/editor-core/src/mate/value.rs`).
The datum's settle still decides three other levered verdicts itself: its
slides' span, their independence, and a read slide lying in what its mates
leave (`Chart`'s `arm`, read at `value.rs` around the `Margin::levered_at`
calls and `independent`). It levers them over its own bundle's arm
(`bundle_arm(0.0, ..)`, `eval/wire.rs` `fold_with`, `Chart::settled_over`),
as before 7922.

Levering them over the session box instead, as the first cut of 7922 did,
is more permissive for span and independence and stricter for the read
slide, and is a datum deciding alone all the same (reviewers A and B on
7922). The answer the sentence asks for is to leave these verdicts pending
beside the chart, as the pole is, and have each carriage decide them over
its own points. That change reaches into `settle`, which every placement
runs, so it is not in 7922.

Row: `datum_carriage::a_datums_slides_along_nearly_parallel_reads_are_decided_by_its_own_settle`
pins the present behaviour.
