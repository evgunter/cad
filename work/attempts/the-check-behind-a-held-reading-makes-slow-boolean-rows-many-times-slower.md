---
id: the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower
kind: issue
title: In a test build the check behind a held reading derives it again at every use, and slow Boolean rows take many times as long
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows, 10503]
---


`geom_core::k_stats::replay_or_derive` checks each held reading it serves, in
every test build (`cfg(test)` and `read-pins-testing`): it derives the reading
again and compares. A release build has no such check.

Measured by the lane of PR 11092, on its branch with main at `30b71e616c8`,
which holds PR 10503:

- One slow `sweep` row, a drilled donut at ε 1e-6, took 26 s with main at
  `da1eed6f350`, though it stopped short at its last body there. With main at
  `30b71e616c8`, and only the comparison that is red on main switched off
  (`main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows`),
  it had run 23 minutes when it was stopped.
- With the whole check switched off, that row and the four others in its file
  take 28 s together.

**Read, not counted:** `topo`'s `Kept::get` asks again for each new decision
frame, so one reading is derived again as often as it is used.

**Not measured:** main by itself, another row, and what the nightly's shards
take since PR 10503. A shard that runs out of its time shows nothing about the
rows that it did not reach, which is why this is not P4.

**Done when** the check costs a slow row no multiple of its time: for example
one check for each held reading and process, or a sample of the uses.
