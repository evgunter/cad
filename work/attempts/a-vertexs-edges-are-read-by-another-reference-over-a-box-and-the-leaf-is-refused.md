---
id: a-vertexs-edges-are-read-by-another-reference-over-a-box-and-the-leaf-is-refused
kind: issue
title: Over a box, a vertex's edges are read against the other solid by another reference than its witness's, and the leaf is refused
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: M
---

`vtxfac::cone_classes` asks on which side of the other solid each edge at a shared vertex leaves. `Cone::reads_with`
(`crates/topo/src/link.rs`) draws an arc to one reference after another until one reads. Over a wide box the first can be
lost with no margin, though its members read by it. The box then answered by a later one, the two records differed with one
answer and nothing open, and the leaf ended `Parted`, which is not split.

**The least pose** (main at `15acb48aec`): the triangle (0, 0), (2, 0), (2, 2) and the rectangle x 1+t to 2+t, y 2 to 2.5,
both 1 high. At t = 0.0015 ± 1e-3 and at 0.25 ± 0.1 no leaf certified, in each of the three operations.

**The cure**: a reference that the box's width loses leaves its name (`link::REFERENCES_PASSED`), so the leaf is split, and its halves
read as the witness does.

**Not taken: asking the later reference whether it speaks for the lost one** (`attempts/one-class-for-an-edge`). An arc
between the two shows for a pose that both read one class, so the wide leaf can stand. Over the 357 of 360 drawn documents
that end within 4.5 GB, that certifies 465 leaves against the name's 462, and 54.636 of width against 54.634, for some two
hundred lines.
