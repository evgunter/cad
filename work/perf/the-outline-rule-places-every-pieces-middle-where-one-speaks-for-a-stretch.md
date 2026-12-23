---
id: the-outline-rule-places-every-pieces-middle-where-one-speaks-for-a-stretch
kind: issue
title: outline_apart places the middle of every piece, where one middle speaks for each stretch of outline between two meetings
status: open
opened: 2026-12-23
priority: P3
cost: M
---

`geom_brep::outline_apart::interiors` places the middle of every piece the
other outline does not run along. A stretch of outline between two meetings
with the other is wholly inside it or wholly outside, so one middle in the
stretch would speak for all of its pieces. Each placing reads the whole
other outline, so the pass costs the product of the two edge counts.

Measured in PR 10004, `f64`, debug build, one pair, main's reader before and
the outlines-first reader after:

| Pair | 4 edges a face | 60 | 512 |
|---|---|---|---|
| Side by side | 1.06 → 0.29 ms | 55 → 12 ms | 2108 → 956 ms |
| Flush, overlapping | 0.35 → 0.28 | 1.07 → 1.02 | 12.1 → 13.3 |
| Crossing | 0.05 → 0.09 | 3.2 → 8.9 | 205 → 620 |
| Clear of each other | 0.14 → 0.19 | 2.5 → 11.1 | 183 → 880 |
| One inside the other | 0.14 → 0.27 | 4.6 → 21.8 | 247 → 1134 |

The `topo` suite's own pairs are small, and there the reader's mean time
fell (0.32 to 0.17 ms). How much of the cost is the middles is read from the
code and not measured apart from the pass over edge pairs, which is a
product too.

**What to keep.** Which middle of a stretch is asked must not make the
answer turn on where a loop starts: one left undecided is no refusal while
another in the same stretch decides. That is a ladder
(`geom_core::ladder::climb`), and a pair on which each choice answers alike.

**What done is.** The last two lines of the table near main's, with the
rule's rows green from every start.
