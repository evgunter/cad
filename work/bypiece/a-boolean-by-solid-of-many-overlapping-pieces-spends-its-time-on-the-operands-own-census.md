---
id: a-boolean-by-solid-of-many-overlapping-pieces-spends-its-time-on-the-operands-own-census
kind: issue
title: A Boolean by solid over many pieces that all overlap spends most of its time on a census that the assembly has already run
status: open
opened: 2026-12-29
priority: P2
---

Found by a reviewer of PR 11130. Bricks that all overlap, each a little past the
last along x and all standing on the planes y = 0 and z = 0, cut by a bar through
every one (debug build, one thread, f64):

| Pieces | the `⊔` alone | the cut |
|---|---|---|
| 4 | 0.17 s | 0.69 s |
| 8 | 0.66 s | 2.3 s |
| 16 | 5.0 s | 11 s |
| 32 | 36 s | 152 s |

Of the 16-piece cut, about 8 s is `SolidPairs::census`
(`crates/topo/src/boolean/solid_pairs.rs`), the at-rest census of the operand,
which says which solids overlap and so run alone. 3 s is the gate's reading of
what the runs made against each other, 1 s the runs themselves, and 0.2 s the
carving and finishing of each piece, which is done once for each. The census is
asked once in a call. But the `⊔` that made the operand ran it too, and a
finished body does not keep what it found of its overlaps, so every Boolean over
the body runs it again; the pair Boolean asks the same (`refuse_overlaps`).

Where the bricks share no planes, 16 take 5 s and 32 take 24 s, and the gate is
the larger part.

## What a fix needs

- The door does not need the census if every solid of a cut's target and of a
  meet runs alone, whether it overlaps another or not. That is also what a
  document's Boolean does today, and is weighed in
  `work/bypiece/the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean.md`.
- Otherwise a finished body keeps which of its solids overlap.
- The gate reads pairs of cells of solids that overlap, and drops what it finds.
  A pair known to overlap needs only its touches read.
