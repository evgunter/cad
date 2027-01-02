---
id: trimmed-area-climb-does-not-refine-the-cells-that-carry-the-width
kind: issue
title: The trimmed area's climb refines the polygon, not the rule cells that carry the width
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-12-23
priority: P2
cost: M
refs: [a-trimmed-face-windowed-at-a-round-recomputes-its-area-at-that-round]
---


## What

The trimmed lane's area (`climb_area`, `crates/geom-brep/src/props/quad/trimmed.rs`)
is refined by reading the trim polygon at `IMAGE_INIT_PIECES · 2^level`
pieces an image. A level splits only the `General` chords, and on them it
halves only the `u` pad. The rule's `v` cells stay at `CHORD_AREA_CELLS`
(64) at every level (`chord_polygon_area`), and the iso chords are never
split on either axis. Where the width sits in those cells, no level
narrows the area much. Since PR 9889 such a reading is held as is
where the part a level halves cannot bring the meter's lever in reach,
and the caller is answered the whole-count enclosure, as it was before.
The cost is width, not soundness.

## Measured (on `4c9dfd051c4`, whose climb ran to the budget; debug, whole count)

- q8 (3,3) "second": width 0.7665, of which 0.6123 is under the iso
  chords at every level. Levels read 0.7665, 0.7579, 0.7536.
- q8 (3,2) "second": width 0.5437 at level 0; levels 1–3 read 0.5363,
  0.5324, 0.5305, unsettled. 46,553 cells.
- In the five faces that climbed to the budget (two in q8, three in
  `the_composite_inner_arm_holds_…`), the iso chords hold 67–85%
  of the width but only 11–20% of the cells, and the lune part is 0.
- Doubling one axis's cells on every chord at level 0, at about twice
  the work, does pay, and the better axis differs by face:
  - q8 (3,3): 0.7665 → 0.5336 (v) or 0.6361 (u);
  - 1:6:1 / steep: 0.8077 → 0.7221 (v) or 0.5074 (u);
  - q8 (3,2) then settles on the share alone, at 17,000 cells.

## What would fix it

A level that refines the cells that carry the width: the iso chords'
cells, on the axis that pays. The level would choose that axis from the
split width.

## Closed (2026-12-26, `quad/area-refines`)

`climb_area` is gone. A block of a trimmed face is cut across `u`, cut across
`v`, or read against a finer polygon, whichever takes the most of its own width
off (`crates/geom-brep/src/props/quad/area_blocks.rs`, `Block::finer`), and the walk picks the blocks.
