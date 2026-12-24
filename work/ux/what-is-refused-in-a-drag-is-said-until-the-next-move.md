---
id: what-is-refused-in-a-drag-is-said-until-the-next-move
kind: issue
title: What is refused during a drag of a value is said only until the next move
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-said
closed: 2026-12-24
pr: 10235
---

## Finding

Ctrl+Z pressed while a value is being dragged is refused on the status line:
"a drag is still open: Cancel drag, in the toolbar, abandons it"
(`Refusal::GestureInFlight`, `crates/viewer/src/session/refuse.rs`). The next
move of the pointer takes the words away, so whoever is still dragging sees
at most a flash. The review of PR 10087 drove it.

Each move of a drag is a `PreviewGesture` or a `PreviewVariableGesture`,
which `frame::acts` (`crates/viewer/src/frame.rs`) counts as an act on the
document, and a batch that acts and is refused nothing clears the line.

It is not enough to answer `false` for the two. A move can be refused as
well, for a value the field cannot take, and the next good move has to take
that line away.

## What would close it

A move that lands clears only what an earlier move of the same drag was
refused for. `an_undo_during_a_drag_says_why_not`
(`crates/viewer/tests/shortcuts_review.rs`) then goes on to move the pointer
once more and finds the words still there.

## Band

P3: nothing is lost, and the drag ends as it would have.

## Closed (2026-12-24)

PR 10235. It stands until the drag ends, and a move that lands clears only what an earlier move of the same drag was refused for.
