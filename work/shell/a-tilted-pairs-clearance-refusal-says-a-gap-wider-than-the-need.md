---
id: a-tilted-pairs-clearance-refusal-says-a-gap-wider-than-the-need
kind: issue
title: the clearance gate refuses a tilted pair with a gap wider than the need it names
status: open
opened: 2026-12-24
---


`wall_clearance` (`crates/topo/src/shell.rs`) takes a tilted pair's gap
short by how far the two planes drift apart over their extent, and its
refusal names the gap at one point and the need. So a user reads "two faces
face each other across 0.0128 m of material and the walls between them need
0.0098 m, so no room is left for a hollow", which its own numbers deny.

The pair is refused where a body exists, too: 32 of 4,800 random extruded
sections with one or two sides opened (review of PR 10439, its probe
`fuzz_sections`, seeds 1 to 4, 400 sections each), all of them this gate,
and the same 32 on main before that PR.

Done when a tilted pair is refused only where its moved walls cross, or,
short of that, the refusal names the least distance between the two faces
over the part they share. `moved_walls_cross` already reads pairs tilted
further on the moved cavity, and may be able to read these.
