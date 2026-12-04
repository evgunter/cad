---
id: a-pick-opening-the-edit-door-starts-a-mate-row
kind: issue
title: Opening the Edit door by a pick appends a fresh mate row, so the loaded bundle alone has no Apply until it is struck
status: closed
opened: 2026-11-02
cost: M
priority: P3
closed: 2026-12-04
branch: doors/place-tool
pr: 8219
---


Found by PR 6300's dual review (NOTE); filed by `placing-bundle-editor` in the fix pass.

`MateTool::pick` with no door open opens the Edit door on the picked copy and appends a fresh row holding the pick as its `on` seat (`crates/viewer/src/matetool.rs`). That is the start of a new mate. A person who meant to edit the loaded values sees `SeatEmpty` until they strike the row. R2's `r2_a_placed_copy_reopens_through_a_pick_and_its_untouched_draft_stands` strikes it by hand.

**Owed (design, light).** Choose between keeping the pick-starts-a-mate rule (the panel offers *strike* beside the new row) and opening on the loaded bundle alone, with the next pick starting the row. The tree's `edit placement` door already opens without a row.

## Ruled (orchestrator, 2026-11-14; design light, no ratified text)

A pick that opens the Edit door on a copy opens on the loaded bundle
alone, with no fresh mate row, as the tree's `edit placement` and the
Transform tool's `MateTool::moving` already do. The next pick starts a
row.

## Not built: larger than it looks (2026-11-14, `placing/p3-editor-batch`)

The code change is one line: the `Opening::Edit` arm of
`MateTool::pick` returns after `reload`, without `add_mate` and without
seating the opening pick. It was tried on PR 6919's branch.
- **It breaks a lot.** It turned 51 integration tests red, out of 148
  run in 16 files: `mate_tool_flow` 13, `bundle_editor` 9,
  `review_bundle_editor_r2` 7, `review_gui4_r2` 5, `mate_kinds` 5,
  `review_bundle_r1` 3, `review_recheck_6300` 2, `rv_matehead_probes`
  2, and one each in `assembly_walk`, `edit_maintenance`,
  `review_gui4_r1`, `story_assembly` and `tree_badges`. Almost all of
  them open the editor with a pick on the copy and expect that pick
  seated as the first row's `on`, through `asm::seat_picks`, the
  `seated` helpers and the story walks.
- **It changes the person's flow.** "pick on the copy, then on what it
  meets" (`mate_tool_ui`'s prompt) becomes three picks: open, `on`,
  `to`.
- **The rule leaves one case open.** On a bundle that already holds a
  mate, the editor's `active` row is 0. So under today's
  `Change::Pick` arm, the "next pick" re-seats that loaded mate rather
  than starting a row, which is what the tree and Transform doors do
  now too. Either the rule's "the next pick starts a row" also
  changes `Change::Pick`, or it holds only for a bundle with no mates.

Cost M. It needs that case settled, then the helpers and the README
placement-editor paragraph moved together.


## The orchestrator's ruling withdrawn (2026-11-14)

The orchestrator ruled "open on the loaded bundle alone" (`placing/log.md`, 2026-11-14) as design light. The trial above shows it is not light:
- it changes the two-pick flow the prompt and 51 rows are built on;
- it leaves the loaded-mate case undecided.

So the ruling is withdrawn, and the row is a design fork again. A designer pair weighs it when the row is taken up. The pair has to answer one question: whether a value edit should commit while the fresh row's seat is empty, which would remove the cost without changing the flow.

## Folded into a wider question (2026-12-04)

This row's question is the opening-pick ruling of `the-transform-tool-and-the-placement-editor-are-one-editor-under-two-names` (its `## The question`, ruling 1), which the two palette doors disagree on. It is ruled there, and built with that row.

## Closed

Built with `the-transform-tool-and-the-placement-editor-are-one-editor-under-two-names` (Ev's ruling 1 on PR 8205): the opening pick seats nothing, and no row is focused on load, so the next pick starts a new row rather than re-seating loaded mate 0 (the case this row's trial left open). A new row's empty seat no longer holds the draft, so the loaded bundle commits without striking it.
