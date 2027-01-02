---
id: area-climb-rows-leave-the-build-charge-and-the-width-model-unguarded
kind: issue
title: No row fails when the area climb's build charge is dropped, or when its narrowing model is loosened
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-12-23
priority: P3
cost: E
---

## What

Found by the review of PR 9889, by mutation at `43d2eace21f`. Nothing
here is wrong in the kernel; three of its details can be lost with no
row, or only a pinned count, going red. All in
`crates/geom-brep/src/props/quad/trimmed.rs`.

- **The build charge** (`polygon_build_work`, charged by `climb_area`).
  With both of its uses removed, `every_call_ends_within_its_budget` and
  `an_area_no_level_narrows_is_read_once` stay green, and only the count
  pinned in `the_area_pass_climbs_only_where_the_share_is_not_the_answer`
  goes red. The 24 flat faces of the first never climb, and its bound
  takes the least a call spends from the same call at a budget of
  nothing, so any cost of a first level passes. The charge is what ends a
  climb whose reads cost nothing. The review could not construct such a
  face: a loop of vertical images alone settles at level 0.
- **The narrowing model** (`halved`). Dropping its clamp to half a
  chord's own width, or counting iso chords in it, reds nothing. Taking
  it off both ends alike reds the unit row on `lever_in_reach` and no
  face.
- **The shift by a held area's level** (`IMAGE_INIT_PIECES << level` in
  `climb_area`) is unchecked, where `level_pieces` beside it is checked.
  No area the lane itself holds reaches it: an unsettled one is handed
  back only where the next level's count exists. `HeldFace`'s fields are
  public, so a caller could.

## What would close it

A face whose climb the build charge alone ends, or a statement in
`climb_area` that no face is one; a face whose verdict turns on each
detail of `halved`, or the detail dropped; and the held level read
through `level_pieces`.

## Closed (2026-12-26, `quad/area-refines`)

`climb_area`, `polygon_build_work`, `halved` and the held level are gone, so
nothing is left to guard. A block's price holds its polygon's pieces
(`W_POLYGON_PIECE`), and what ends a walk is the walk's own budget.
