---
id: a-duals-gather-copies-its-aggregate-out-twice
kind: issue
title: A gather at a dual copies its aggregate out twice, once for the flush and once for its gate, and completes the copy's rows each time
status: open
opened: 2026-12-20
priority: P2
cost: M
---


## The finding

Found by the replay switch's review (PR 9610). A gather at a dual
(`editor_core::product`) asks `AtRestPolicy::flush_at_rest` of its raw
aggregate, which at a dual copies the aggregate out
(`topo::over_base::copied`) to run the base's flush, and then finishes
the graft (`finish_assembled`), which copies the same aggregate out
again for the base's gate. Each copy re-certifies every edge and chart
row, and each finish completes the copy's rows again.

## Asks

One copy per gather: the flush read off the gate's base (the census
and the flush are both the base's), or the flush handed the finished
pair. Measure the gather's share before and after.
