---
id: the-chart-lanes-symbols-still-say-trimmed
kind: issue
title: mesh: the chart lane's symbols still say trimmed, and two names are the retired lane's
status: open
opened: 2026-12-07
priority: P4
cost: C
---


## What

Since unit 6 (`rectangle-faces-move-to-the-chart-lane`, PR 8613) every
face that is not a plane takes one lane, which the prose calls the chart
lane. Its symbols keep the name it had as one lane of three:
`mod trimmed` (`crates/mesh/src/trimmed.rs`), `Lane::Trimmed`,
`TrimmedFace`, `tessellate_trimmed`, and the `trimmed::` paths other
crates' docs and rows cite. Unit 6 did not rename them: a rename across
that many files in a unit under review hides the unit's diff.

Two more names, from the unit's delta reads (both `unsure`):

- `trimmed::loop_polygon` carries the name of the retired
  `walk::loop_polygon`, which the unit's item lists as gone. The
  function is the chart lane's own polygon builder; the name reads as
  the retired one surviving.
- `mesh::boundary` (the crate-private module that was `walk.rs`) holds
  four things under one name, as `walk` did: loop traversal, a
  triangle's side key, the fan census and the edge-curve read. Its
  module doc lists them.

## The chore

Rename the module, the lane variant and the face type to say "chart",
with every citation in `crates/`, `scripts/gates/`, `work/` territory
globs and the README pages; decide whether `loop_polygon` and
`boundary` want other names while there. It is mechanical, and it
collides textually with every branch that touches the lane, so it rides
a unit that already owns `trimmed.rs` at a quiet moment (after the
angular-cap unit, PR 8686, lands), or goes in a chore bundle.
`python3 scripts/work.py lint` after the rename: a territory glob in
another program's `program.md` that names a moved file goes red there.
