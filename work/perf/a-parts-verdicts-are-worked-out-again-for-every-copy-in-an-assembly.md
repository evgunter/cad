---
id: a-parts-verdicts-are-worked-out-again-for-every-copy-in-an-assembly
kind: issue
title: An assembly works out a part's own verdicts again for every copy of it, and again when one copy moves
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: H
pr: 10591
---

Measured on `newverbs/thread-scale-probe` (`probes/thread-scale`, 2026-12-24;
4 cores, release, debug assertions off). The spring is a square wire lofted
through 193 stations, with 1,544 control points, standing in for a bolt.

| for each copy of one spring | seconds |
|---|---|
| the connectedness check (`editor-core`'s `checks/pieces.rs` `uncountable`, into `topo::classify_shells` and the volume integral) | 8 to 9 |
| the census in the assemble node (`sweep_edge_edge`) | 0.25 |

Both follow the number of copies and the number of control points, with
the copies far apart: 252 s for the assemble node at 1,000. A lone spring
pays 0.15 s of census, so the lane reads that as each copy's own edges met
against each other again. Moving one copy pays for all of them again
(63.8 s at 300).

What a part's own cells say of each other is the same wherever the part
stands, so it can be asked once and carried to its copies. The carry of a
finished operand's facts is EMBEDGATE's
(`a-finish-carries-the-embedding-facts-of-unchanged-face-pairs`) and is
the nearest thing to copy. The connectedness half is gone: the check
counts solids and decides nothing (PR 10517, 2026-12-24), so the first
line of the table no longer holds. The census is left.

**Done (PR 10591).** The gate of a `⊔` reads a part's own pairs once for
all its copies (`crates/topo/src/census.rs`, `OwnPairs`). Moving one copy
of 300 springs costs the assemble node 1.07 s, from 90.2 s. What still
reads every copy is
`some-arms-of-an-assemblys-census-still-read-every-copys-own-pairs`, and
how the saving can be lost is
`one-undecided-own-pair-puts-every-copy-of-a-part-back-in-place`.
