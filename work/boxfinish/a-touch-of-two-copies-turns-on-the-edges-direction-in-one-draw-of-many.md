---
id: a-touch-of-two-copies-turns-on-the-edges-direction-in-one-draw-of-many
kind: issue
title: Whether two copies touch turns on the edge's direction in a rare draw, so a geom-brep fast row goes red on about 2% of its seeds
status: closed
opened: 2026-12-24
closed: 2026-12-24
branch: boxfinish/a-mirrored-edge-may-read-none
priority: P1
cost: M
pr: 10887
---

`contact::tests::two_copies_rows::two_copies_read_the_class_of_their_leave_directions`
(`crates/geom-brep/src/contact/tests/two_copies_rows.rs`) draws its cases by a seed that
varies. Of 260 runs on 2026-12-24, 5 went red, each on one drawn pair at `theta = 0`: the
pair and its swap read one answer (`touching` or `none`), and the mirrored pair the other.

Replay with `CAD_FUZZ_SEED`: `0x67e0040b4270493d` (round 134), `0x9c02b89189c708f2` (129),
`0xcf5a78317d3cffc6` (19), `0x3995d3bc3eab2e3a` (105), `0xc464a05cb5b3570e` (82).

Found by PR 10819, which touches nothing that `contact` reads. The row came with
10d9903d92. Whether the reader or the row's expectation is wrong was not looked at: a pose
whose touch stands at the band's edge may read either way.

**Cause and cure** (2026-12-24). The row expected too much, and the reader's bound is loose. All five draws have one piece, beside a joint where the edge's curve slows by orders of magnitude, whose bound on the sine is its rounding times `1e7` and lands on either side of ε. An edge and its mirror image then read one class and none, never two classes. The row now holds the two to one class where the edge owes it (`Copy::owes_its_mirror_its_class`): 500 seeds at each of ε = 1e-9, 1e-6 and 1.37e-12 pass, and a reader that never halves the piece at the edge's start fails 20 of 20. The loose bound is `a-smallest-piece-where-an-edge-slows-bounds-its-sine-far-past-its-size`.
