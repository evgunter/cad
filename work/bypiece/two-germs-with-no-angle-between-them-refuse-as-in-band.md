---
id: two-germs-with-no-angle-between-them-refuse-as-in-band
kind: issue
title: Two directions at one point whose order reads exactly zero refuse as in band
status: open
opened: 2026-12-29
priority: P2
---

Found by BYPIECE, over drawn bricks with whole corners (PR 11130). Each scene
is one run of `topo::boolean_op_with`, shrunk to the fewest bricks that refuse so.

`GermOrderRead::Order` refuses `Escalated` with a margin of exactly 0, which the
refusal tells as a reading in band. No tolerance changes it.

- A union: the assembly of `[2, 3] × [1, 3] × [2, 3]` and
  `[1, 3] × [1, 2] × [3, 4]`, united with `[2, 4] × [0, 4] × [0, 3]`.
- Two discs of radius 0.5 that touch along a line, 1 high and in one assembly,
  cut or met by any slab across the line. Each disc by itself is cut.
- A square post on a plate, met by a round pin of the post's own half-width.

The last two are built today by a document, whose Boolean cuts each piece by
itself (`crates/editor-core/src/eval/wire/distribute.rs`), and refuse where one
run reads both
(`work/bypiece/the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean.md`).

## Done when

Each scene builds, or refuses for a reason that the scene has.
