---
id: a-keyed-shaft-whose-inset-slides-a-seam-into-the-keyway-refuses
kind: issue
title: a keyed or slotted shaft does not shell where the inset slides its seam past the keyway's side
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: shell/keyed-shaft
---

Found by `shell/seam-slides`. A shaft of radius 10 mm with a keyway of half width
3 mm, shelled by 1 mm. The keyway's side meets the wall where `R·sin β = 3` mm, and
on the inset walls, of radius 9 and half width 4, where `9·sin β = 4`: at 17.5° and
at 26.4° from the keyway's middle. So a seam at any angle between the two stands
clear of the keyway on the shaft and in the middle of it on the inset wall. Each
such shaft refuses, on `sweep`'s own bodies:

- a keyway between two ends of its own, the seam at 20°: `ShellError::NotValid`
  (`CycleOffFaceSide`), from the finish, which names nothing to change;
- a keyway that runs out of one end, the seam at 25°:
  `ReplaceFaceError::MovedCornersPass`, naming an edge and no face.

With the seam at 12° or 17°, where the keyway cuts it already, both shell to their
volume and mesh. No user placed the seam.

Every wall of a keyed shaft is a plane or about its axis, so
`offset_charts_together` moves it, and not the chart-by-chart door, which takes such a
cut off and lays it again
(`a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses`,
`crates/topo/src/cuts.rs`). A fix has the axial door do the same: take off the
line that its refusal names (`cuts::refused_on`), move the rest itself, lay the
line, and return the map (`MovedCells`), as `replace_face::move_without` does for
the chart-by-chart door. The first keyway's refusal comes from the finish and
names no cut, so the door needs `moved_edges_apart` on what it moved.
