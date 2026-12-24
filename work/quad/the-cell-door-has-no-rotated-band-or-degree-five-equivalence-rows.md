---
id: the-cell-door-has-no-rotated-band-or-degree-five-equivalence-rows
kind: issue
title: The cell door's bit-equivalence with a whole-face round has no rotated-band or degree-5 composite row
status: open
opened: 2026-11-30
priority: P3
cost: E
---

## What

`geom_brep::props::quad::nurbs_patch_face_cells` reads a rectangle
face's knot-span cells at their own rounds. PR 7884's claim C4 is that a
cell's enclosure at a round is the same span's in a whole-face round,
bit for bit, and a reviewer's executed probe held it on the conic
torus. Two shapes are unpinned:

- **A rational band rotated 0.3 rad**, rounds 0–2: a cell read alone,
  or mixed with other cells at other rounds, matches an every-cell read
  (`CellRounds::Every`) bit for bit, and a one-span tile's cell matches
  the whole face's.
- **A degree-5 polynomial composite with 2×2 C⁰ spans**, the same
  three comparisons (the polynomial composite arm, not the rational).

## What a fix does

Two rows beside `review_6092_probes`' tile rows, each comparing
`CellRead::flux` and `removable` by bits across the three reads.

(2026-12-24) Re-banded P2 to P3: these are missing rows for a property that a reviewer's probe has already held, and a guard does not take the band of what it guards.
