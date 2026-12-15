---
id: a-short-curved-edge-read-as-a-wall-image-or-a-run-is-read-from-one-end-only
kind: issue
title: A short shared curve read through a corner by a torus wall image, or as one run with its other edge, is read from that corner alone: its far end in the cell refuses
status: open
opened: 2026-12-15
priority: P3
cost: M
---


## Finding

Filed by `embedcorner/curved-far-corner` (PR 9420), the §5 sweep's
residue. That PR reads a short shared curve `E` from both its corners
where the curve is read alone through its corner `V` and continued past
both ends (`injective.rs` `far_through`, asked from `present_curved_as`
and read in `graph_read`). Two other readings of a curve through a corner
still stop at `E`'s other end `V′` when `V′` is in the cell:

- **A torus's wall image** (`present_wall`, `Reading::Wall`): it continues
  the wall past `V` alone (`through_of`) and reads the corner's other edge
  by `leaves_graph`. A cell holding `V′` too refuses `Local` at every
  depth that holds both.
- **One run through `V`** (`graph_read`'s run arm, `line_onward` /
  `curve_onward`): where `O` is not decided onto `E`'s face side, `E` up to
  `V` and `O` past it are read as one run. `far_through` reads only the arm
  where `O` is read alone (`run.is_some()` refuses), because past `V` the
  curve's continuation bounds nothing on the run's far side. A run's
  version would read `O′` from `V′` against the run's graph instead.

No witness reaches either: no measured body holds a cell with both ends of
a short wall image, or of a short curve whose corner is a run. A fix is
owed only when one does.

No row pins the run arm's refusal either. With `run.is_some()` dropped
from the far end's refusal in `graph_read`, every `topo` `injective::`
row stays green, and so do the needle and oblique-cut rows (hosted
probes 49629494127 and 49630686631, mutant MF2 of PR 9420). A
run's far reading, if one is written, owes a row where `O` reads as a
run and `O′` leaves `V′`. That row would also pin this refusal.
