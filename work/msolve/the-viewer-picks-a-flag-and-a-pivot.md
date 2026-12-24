---
id: the-viewer-picks-a-flag-and-a-pivot
kind: unit
title: the viewer picks a flag (a face, then an edge) and a pivot (a face, then a vertex, or a rim), and mates and draws both
status: open
opened: 2026-12-24
priority: P1
cost: M
---


## What

Split from `flag-and-pivot-pose-kinds`, whose kernel half builds the two
kinds. The viewer compiles against them. Nothing in it writes one, and how
it shows a document that holds one is not tested.

## Owed

- The mate tool's pick: a face and then one of its edges is a flag, a face
  and then one of its vertices is a pivot, and so is a circular edge, a
  cone or a torus.
- The snap that seats a copy by a mate of either kind, and the marks that
  draw one.
- The placement editor's rows for the one value each leaves: a flag's
  slide along its line, a pivot's spin.
- The way out of an overconstrained pair (`crates/viewer/src/one_mate.rs`):
  an axis and a plane, or an axis and a point, are offered as one frame
  mate, which also fixes the spin. A pivot mate says the two and leaves it.
- "This side level with that side" from two picked faces, which is a flag
  cut from two planes (`PoseDef::Cut`).

PLACING and CHROME hold parts of this ground
(`python3 scripts/work.py territory --files -`): announce it there first.
