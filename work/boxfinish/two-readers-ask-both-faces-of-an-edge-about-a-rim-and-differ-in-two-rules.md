---
id: two-readers-ask-both-faces-of-an-edge-about-a-rim-and-differ-in-two-rules
kind: issue
title: off_the_rim and leaves_a_rim ask one question of an edge's two faces, and each has its own rule for the answer
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found by the style review of PR 11685, read and not run.** `off_the_rim`
(`crates/topo/src/boolean/reduce.rs`) and `leaves_a_rim`
(`crates/topo/src/boolean/sectors.rs`) each walk an edge's two faces with
`climb_agreeing`, ask `span_on_locus` of the edge and that face's rim, and read which
ends are on it. The one tells which ends touch the partner, the other to which side an
edge leaves it. They differ in two rules:

| | `off_the_rim` | `leaves_a_rim` |
|---|---|---|
| which ends count | both | the one at this vertex |
| a face with no side (`CoverSide::Unread`) | answers | is not asked |

The first is a parameter. Whether the second is one rule for both is the question: a
side is what `leaves_a_rim` returns, so a face with none has no answer to give there,
but it could still say that the edge has an end on its rim.

**Done when** one function asks an edge's faces about their rims and both read it, or
the reason that they must differ is written at each.
