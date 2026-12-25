---
id: a-separating-gap-left-open-splits-a-rod-and-half-balls-box
kind: issue
title: One separating reading splits the box of a rod joined with a half ball, from a half-width between 1e-5 and 1e-4
status: open
priority: P2
cost: E
opened: 2026-12-24
---

**Measured** at ε 1e-9 on `boxfinish/a-half-ball-on-a-rod-certifies`: a rod of
radius 1 and a half ball on its cap, joined as a document, the rod's length 2 free
within a half-width.

| half-width | |
|---|---|
| 1e-10 to 1e-5 | one leaf certifies the whole box |
| 1e-4 | one leaf leaves the union undecided; two leaves certify it |
| 1e-3 | one leaf leaves the union undecided; sixteen certify it |
| 1e-2, 1e-1 | one leaf leaves the union undecided; not driven further |

At 1e-4 and 1e-2, the two that were looked at, one question is open and no other:
`SeparatingRead::Gap` (`apart_along`, `crates/topo/src/separating.rs`), once and
twice. Its enclosure is `[-6.15e-8, 7.25e-9]` at 1e-4 and `[-1.41e-4, 9.36e-5]` at
1e-2.

**Read**: `apart_along` answers `false` for an undecided gap, "not shown apart", and
its caller goes on. So the reading is one-sided and what follows may hold either way,
which is the shape `k_stats::one_sided` is for. Not read: which two items these are,
who asks, and whether what follows holds without it. A caller that builds on "not
apart" needs the reading on the record.

ATTEMPTS' `attempts/pair-walk` (PR 10503) changes this file.

**A bell leaves the same question.** A rod of radius 1 and length 2 ± h, unioned with a 60° flare on its
rim, leaves nothing open at `f64`, nor over the box at `h` = 1e-10, 1e-8 and 1e-6. At 1e-3 it leaves
`SeparatingRead::Gap` open twice, over the box alone.
