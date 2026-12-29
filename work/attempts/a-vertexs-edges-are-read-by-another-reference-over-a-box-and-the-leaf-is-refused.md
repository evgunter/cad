---
id: a-vertexs-edges-are-read-by-another-reference-over-a-box-and-the-leaf-is-refused
kind: issue
title: Over a box, a vertex's edges are read against the other solid by another reference than its witness's, and the leaf is refused
status: open
opened: 2026-12-29
priority: P1
cost: M
---


`vtxfac::cone_classes` asks on which side of the other solid each edge at a shared vertex leaves. `Cone::reads_with`
(`crates/topo/src/link.rs`) draws an arc to one reference after another until one reads. Over a box the first ones may be
placed nowhere, where the witness's are placed at once. Each step stood on the record, so the two records differed with one
answer, and the leaf ended `Parted`, which no split mends.

**The least pose** (main at `15acb48aec`): the triangle (0, 0), (2, 0), (2, 2) and the rectangle x 1+t to 2+t, y 2 to 2.5,
both 1 high. At t = 0.0015 ± 1e-3 and at 0.25 ± 0.1 no leaf certifies, in each of the three operations. At
0.0015 ± 1e-5 and 0.25 ± 1e-3 one leaf does.

**The cure** (`Cone::side_tied`): the side is one answer on the record. A member may read by a reference that its box went
past, so each of those is asked whether it reads alike (`Cone::one_class`), by the arc between it and the one that
answered. One that is not shown to is left by name, and the leaf is split.

**What it does not reach**:

- `recl::resolve_edge_edge` still leaves each step. No drawn document parts there.
- A reference in band at the witness itself stays open
  ([row](a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers.md)).
