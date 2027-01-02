---
id: a-pipe-and-a-bend-of-another-radius-are-left-open-by-a-crossing-off-the-face
kind: issue
title: A pipe or a rod and a bend of another radius, built over a box, are left open on the search for a crossing and part from their members
status: open
opened: 2027-01-02
priority: P2
cost: M
---

Five of 150 drawn documents, one radius `r = 1 ± 1e-6` boxed through both bodies, one leaf at `Sym<Interval>`, ε 1e-9.
Each builds, leaves `HalfAngleRead::BisectedSide` open 4 times and nothing else, and parts from all three members it was
held against, where the leaf reads `VertexFaceRead::Curved` and the member `VertexFaceRead::Plane`, at the verdict named:

| document | the two bodies, axes meeting but for 37 | made | parts at |
|---|---|---|---|
| 14 | pipe `r`, height 2; bend `r − 0.4`, −1.2 rad about an axis 3 off | union | 2024 |
| 27 | rod `r`, height −2; bend `r − 0.25`, a quarter turn, 3 off | union | 1376 |
| 37 | bend `r`, a quarter turn, 3.58 off; pipe `r + 0.3`, height −2, 0.08 aside | intersection | 1986 |
| 73 | pipe `r`, height −2; bend `r − 0.4`, a quarter turn, 3 off | union | 2048 |
| 88 | bend `r`, a quarter turn, 3 off; rod `r + 0.3`, height −3 | intersection | 1376 |

**They were whole for a while.** Before PR 11934 they were open, on the same reading 4 or 8 times. At that PR's first head
they were whole. They are open on main as it was merged (c7385503513). Its last changes put back, on purpose, the
readings of a crossing beside a pierce, and those of an edge whose ends straddle the wall
(`straddled_crossing` in `crates/topo/src/boolean/reduce.rs`), since there one answer could let a box stand over a member
that refuses. That one of the two is the cause is inferred, **not traced**.

**Next step**: find which of the two these edges take. If it is the straddle, a way that tells "a crossing, off the
face" from "no crossing at all" by one verdict would let the rest of the walk go.
