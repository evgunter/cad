---
id: main-red-a-plane-across-a-wall-closed-on-itself-refuses-its-split-at-the-merge
kind: issue
title: Main red: a plane across a wall closed on itself refuses its split at the merge, by an arm reading that is invalid, and not by the name its row wants
status: open
opened: 2026-12-29
priority: P2
cost: E
---

`topo::all a_face_across_its_walls_seam_at_rest::a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name`
(slow set) fails on main 8fec954095c at ε 1e-9, on its first pose:

```
cut at 0 and 0.5: Some(Finish(Merge { side: Above, error: KeptBoundaryUndecided {
  .. MustCarryEscalation { rung: Arm, escalation: WedgeEscalation { rung: Arm,
  diag: Indeterminate { margin: MarginDiag(Invalid), .. },
  predicate: "geom_brep::WedgeRead::Arm" } } } }))
```

It passed on the head of PR 11663, before main's merges of 2026-12-29. An
invalid margin is a reading that returned no number, and not one in band. Not
bisected.
