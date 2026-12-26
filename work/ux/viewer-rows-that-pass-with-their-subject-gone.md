---
id: viewer-rows-that-pass-with-their-subject-gone
kind: issue
title: Three in-file viewer tests pass when what they are about is never drawn or never asserted
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Read from the code and not run.

- `rev_grid_spots_are_round_in_the_unit_at_the_bits`
  (`crates/viewer/src/drafts.rs:3836`) says that the place chosen for a circle
  reads as round millimetres. It prints the three numbers and asserts nothing
  about them.
  `a_new_circle_is_put_inside_the_outline_clear_of_the_others` below it asserts
  roundness to `1e-9` mm, so what is left for this row is the exact spelling its
  name promises: assert that, or delete the row as a duplicate.
- `rev_no_frame_shows_the_row_moved` (`crates/viewer/src/app.rs:8881`) looks at
  40 frames for the depth row's doors. The `filter_map` skips each frame that
  does not draw them, so the row passes if all 40 leave them out. Require the
  doors in every frame, or count the frames that drew them.
- `a_deleted_placements_pending_line_spells_no_tag`
  (`crates/viewer/src/app.rs:21961`) is about the placement editor's pending
  line, and asserts only that no text holds the placement's tag. It passes if
  the editor closed or drew no such line. Assert the line first, as the row
  above it does with `INCOMPLETE_MATE`.

## Read 2026-12-26 (nothing run)

All three still stand on main, at moved lines (find them by name).
`rev_grid_spots_are_round_in_the_unit_at_the_bits` still only `eprintln!`s.
`rev_no_frame_shows_the_row_moved` already collects one entry a frame in
`ys`, so requiring the doors means replacing its `filter_map` by a check that
`find` is `Some` in each entry; whether every frame does draw them needs a run.
`a_deleted_placements_pending_line_spells_no_tag` still asserts only the
tag's absence.
