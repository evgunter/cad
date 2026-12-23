---
id: a-combine-drops-a-free-moved-operand-back-where-the-model-has-it
kind: issue
title: a combine places an operand from another space at the identity of the first operand's space, so a body the person free-moved jumps back from where it was shown, with nothing said
status: closed
opened: 2026-12-13
priority: P2
cost: M
refs: [place-where-shown-has-no-gesture]
closed: 2026-12-23
pr: 9153
branch: ux/ev-holes-checks
---


Filed by a filer lane for the UX orchestrator, 2026-12-13, from a design review's finding. Read in the tree at `3344c734d4`; not driven.

## Finding

The Boolean tool's commit (`DocSession::add_boolean`, `crates/viewer/src/session.rs:4403-4435`; also the per-member subtract at `:4637-4648`) inserts through `insert_boolean` (`:6939-6946`). That calls `in_one_space` (`:7135-7160`). Each later operand that lives in another space and is no copy is placed into the first operand's space with `Node::place(operand, home, stand().bundle())`. `stand()` is `Placed::identity()` (`crates/editor-core/src/mate/pin.rs:429-431`), so the operand stands at the identity of the first operand's axes.

The combine path reads no display state. A free-move is a display frame keyed by the moved space (`crates/viewer/src/display.rs:2002-2007`, `free_move_of`; DI5 in `crates/editor-core/IDENTITY.md:30-32`). Neither `in_one_space`, `combine_in_world` (`session.rs:5206`) nor `copy_off_space` (`:7199`) consults it.

So: free-move body B, in its own space, to where it should sit on body A, then combine A with B. B is placed at the identity of A's space and drawn there, not where it was shown. The result is the model's answer, and the person is told nothing.

The combine is right not to read the frame. "The viewer's display location is never read" (`docs/INTENT-STAGE3-SPEC.md:279`), and free-move is display state, "never persisted into the recipe" (`crates/viewer/GUI-DESIGN.md:88-90`). The defect is the silent jump. The display frame is the person's statement of where B goes, and the commit discards it without a word.

Unverified (not driven): what is drawn after the commit, and whether the old space's free-move is pruned or lingers (`DisplayState::prune`, `display.rs:2467`).

## Design question

What the Boolean tool does when an operand's space is free-moved:

- say it before the commit ("B is shown moved; the combine places it where its space stands, not where it is shown"); or
- offer to place B first, which is the undesigned gesture of `work/doors/place-where-shown-has-no-gesture.md` (P3, design). That row asks what such a gesture authors; it does not mention the combine; or
- refuse the commit while an operand is free-moved.

`place-where-shown-has-no-gesture` asks first whether a gesture is needed at all, and this row is a case where it would be. Weigh the two together.

## Priority and cost

P2: it does not block authoring (the body can be placed with the placement editor before combining) and entrenches nothing, but the first combine after a free-move is a likely move and its result surprises. M: a notice in the Boolean tool is small; the offer depends on the gesture's design.

## Closed

2026-12-23, PR 9153. The tool says it before the commit and makes no offer: where a
free move draws two operands apart from where the model has them, there is
no commit button, and the panel says that the body would jump and to place
it where it should stand, or take the free move back, first
(`crates/viewer/src/session/refuse.rs`). No gesture that places a body where
it is shown was needed; `place-where-shown-has-no-gesture` keeps that
question.
