---
id: a-union-on-a-rim-that-two-sheets-hold-refuses-at-the-role-read
kind: issue
title: A union on a rim that two sheets of the other solid hold refuses SectionLoopUndecided, where the intersection and the difference build
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
---

**Found** by the review of PR 11872 (its M1).

**The document**, all about the `y` axis:

- a cylinder of radius 2, `y` from −1 to 0;
- less a full turn of the triangle `(1, 0) (0.7, -0.5) (1.3, -0.5)`, whose apex runs a circle of radius 1 in the
  cylinder's top;
- and a half ball of radius 1 on that circle: the unit ball with its poles on `y`, cut by `x = 0`, and turned a quarter
  turn about `z` so that its flat face lies on `y = 0`.

**What refuses.** The union, either way round, stops at `Join(SectionLoopUndecided)`, on PR 11872 and on its merge base
`63971a4221`. The intersection and the difference build with that PR, and refused `CoincidentShell` before it. A brick
`[-2, 2] × [-1, 0] × [-2, 2]` in the cylinder's place does the same. Without the ring every operation builds.

**Why** (read, and not traced in a run). Where no point of a section loop's regions finds a side, the join reads them
beside the loop's chords (`join::seam_germ_side`), against the one sheet of the other solid that holds a chord's middle
(`join::holding_side`). Two hold this one: the rim where the top is parted, and the ring's apex. So it reads nothing. The
shell's own reading, `join::beside_line`, takes every sheet.

**What a cure is.** One reader for both, which reads the sheets about the line in their order about it, the nearest on
either side saying what lies there. It is right as well for a void's edge that lies in the outer face from within, where
"into any sheet is in" is not (`beside_line`, *The premise*). `held_side` and `side_of`, and the midpoint reading spelled
twice in `seam_germ_side` and `beside_line`, become one.

**Done when** the two unions build, and a ring void under a face, by `topo::insert_voids`, has a row of its own.

## Closed (2026-12-27)

Both unions build, either way round, in `crates/sweep/tests/a_rim_that_several_sheets_hold_is_joined.rs`. The one reader
is `boolean::join`'s `material_beside`: the solid's link at the line's midpoint, by parity (`link::Cone::reads_tied`).
`held_side`, `side_of`, `wedge_side` and the convexity of an edge are gone from the join. A void whose edge lies in the
outer face from within, and one whose edge lies in the outer edge, are rows of the reader
(`crates/topo/src/boolean/join/material_beside_rows.rs`). What the first order does not say is
`a-side-beside-a-line-is-read-to-first-order-alone`.
