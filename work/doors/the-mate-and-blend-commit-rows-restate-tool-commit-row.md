---
id: the-mate-and-blend-commit-rows-restate-tool-commit-row
kind: issue
title: the mate and blend commit rows restate tool_commit_row's commit, Cancel and close shape by hand
status: closed
opened: 2026-09-30
closed: 2026-12-24
priority: P4
cost: M
---


## Finding

Found by AUTH-12's fix-pass review (PR 3573). `tool_commit_row`
(`crates/viewer/src/pane/create.rs`) is documented as "the one place
[the combining tools'] two halves of the close rule live". It paints the
commit button (`kind.commit()`), queues the op or says the fault through
`kind.says`, and closes the tool on Cancel. Two panels repeat that shape
by hand:

- **`blend_commit_row`** paints `ToolKind::Blend.commit()`, pushes the
  op or says a `BlendError` or a length fault through
  `ToolKind::Blend.says`, and closes on Cancel. The same
  `let mut close` / `ui.horizontal` / `if close { self.tools.close() }`
  frame is written out again. What differs: a third button
  (`clear_picks_button`) between commit and Cancel, and the op is built
  from `self.tools.blend()` at the click rather than from a copy the
  panel took. `tool_commit_row`'s `op: impl FnOnce(&Drafts)` cannot
  borrow the tools while `self` is borrowed.
- **The mate panel's commit row** (in `mate_tool_ui`) paints
  `ToolKind::Mate.commit()` and says its refusals through
  `ToolKind::Mate.says`. Unlike the others, it closes the tool at its
  own click on `Ok` (`ToolKind::commits` answers `false` for `Mate`, so
  the application does not close it), and it reads the landed pair to
  build its proposal.

So the three rows share the button, the fault sentence and the Cancel
door, and differ in their close rule and in what the op is built from.
Folding them means either giving `tool_commit_row` a middle slot and a
close-on-commit flag, or stating why these two stay apart. Choosing
between those is the work, which is why the cost is M rather than E.

## Moved (2026-10-26)

AUTHTAIL folded into DOORS (Ev, in chat, 2026-10-26): both were AUTHOR's
successors on the viewer authoring files. Id and body unchanged.

## Unparked (2026-11-01)

Its trigger, D′3 (PR 5636), merged at `29110056`. A PR number in `blocked_on` is not checked by lint, so the row read as parked on a trigger that had already fired. Re-read it against D′3's placements and tools before dispatch. (DOORS orchestrator)

## Moved (2026-11-01)

Cut from DOORS into HELD (DOORS over budget at 52 of 30 once D′3's triggers fired; `work/doors/log.md`, 2026-11-01). Id and body unchanged. (DOORS orchestrator)

Moved from HELD to DOORS on 2026-11-20, by `git mv`, when HELD merged into DOORS: HELD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one DOORS carries.

## Re-read (formwords/seat-vocab, PR 7374, 2026-11-22)

Both halves are gone as of that PR. `blend_commit_row` folded into
`tool_commit_row`, which now takes the tool's formed commit
(`Result<ClickWork, CommitFault>`) and an optional `Clear picks` count.
The blend op is formed every frame, so nothing at the click borrows the
tools. The mate panel no longer has a commit row: the placement editor
offers each change as it is made. Closing this row is DOORS' call.

## Closed (2026-12-24, tracker clean-up): fixed

`blend_commit_row` is gone: the blend tool draws its commit through `tool_commit_row`, whose `held` argument is the middle slot (`Clear picks`) this row asked for (`crates/viewer/src/pane/create.rs`). The mate tool is gone, and the Place tool that took over from it commits through the placement editor.
