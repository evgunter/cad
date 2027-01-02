---
id: a-keyed-shaft-whose-inset-slides-a-seam-into-the-keyway-refuses
kind: issue
title: a keyed or slotted shaft does not shell where the inset slides its seam past the keyway's side
status: closed
opened: 2026-12-26
priority: P1
cost: M
branch: shell/keyed-shaft
pr: 12242
closed: 2026-12-29
---

Found by `shell/seam-slides`. A shaft of radius 10 mm with a keyway of half width
3 mm, shelled by 1 mm. The keyway's side meets the wall where `R·sin β = 3` mm, and
on the inset walls, of radius 9 and half width 4, where `9·sin β = 4`: at 17.5° and
at 26.4° from the keyway's middle. So a seam at any angle between the two stands
clear of the keyway on the shaft and in the middle of it on the inset wall. Each
such shaft refused, on `sweep`'s own bodies:

- a keyway between two ends of its own, the seam at 20° or 25°:
  `ReplaceFaceError::MovedEdgesMeet`;
- a keyway that runs out of one end, the seam at 20° or 25°:
  `ReplaceFaceError::MovedCornersPass`, naming an edge and no face.

With the seam at 12°, where the keyway cuts it already, both shelled. No user placed
the seam. A flat or a slot along the whole shaft leaves no seam on its wall, so a
D shaft and a splined one shelled before too.

Every wall of a keyed shaft is a plane or about its axis, so
`offset_charts_together` moves it, and not the chart-by-chart door, which takes such a
cut off and lays it again. The axial door now does the same, by the one loop that both
call (`cuts::move_past_cuts`), and returns the map of the cells (`MovedCells`). The
rows are `sweep::all shell_keyed_shaft`, the last of
`step-import::all a_read_back_body_whose_seam_slides_shells`, and
`editor-core::all a_shell_names_the_parts_of_a_recut_seam::a_keyed_shafts_cavity_names_the_seam_that_its_keyway_cuts`.

Stepped and chamfered shafts shell too where the seam and the keyway leave a sliver of
the step's ring or of the chamfer, and a seam that stands on the keyway's own side
does. **Left:** a cone's seam that crosses the side
(`a-cones-seam-that-crosses-a-flats-edge-leaves-a-hyperbola-in-two-that-does-not-join`).

A keyway no wider than two walls still refuses, by another gate: this shaft with a
keyway 1.6 mm wide, its seams clear of it, refuses `ShellError::WallClearance`
(`a-slot-narrower-than-two-walls-refuses-a-shell`).
