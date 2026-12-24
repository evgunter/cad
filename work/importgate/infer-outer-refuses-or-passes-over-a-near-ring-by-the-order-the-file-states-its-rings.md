---
id: infer-outer-refuses-or-passes-over-a-near-ring-by-the-order-the-file-states-its-rings
kind: issue
title: infer_outer refuses on a ring near a candidate's boundary, or passes over it, by the order the file states the rings
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: E
---

By reading, not run (PR 10209's sweep for loops over a file's entities that
act on the first reading they meet).

`crates/step-import/src/chart.rs`'s outer-loop inference reads each candidate
ring against the others in the file's order. A ring outside the candidate
ends that candidate (`contains_all = false; break`), and one whose first
sample reads Zero or in band of the candidate's boundary refuses the file
(`RingsTouch`, `UndecidableAtEps`). So with a candidate C, a ring clear
outside it and a ring touching it, C is passed over where the clear one is
stated first and the file refuses where the touching one is. Whether the file
then imports turns on whether another candidate's reading meets the touching
pair too, which was not worked out. It takes a face of three bounds or more.

**What done is.** Every ring is read against a candidate before the candidate
is judged, and one clear outside it decides that it is not the outer, or a
test shows that no order changes the outcome.

## Closed (2026-12-24, tracker clean-up): merged into `import-infers-the-outer-loop-from-a-sampled-polygon`

The order of the rings is part of the same containment reading. The finding is carried there.
