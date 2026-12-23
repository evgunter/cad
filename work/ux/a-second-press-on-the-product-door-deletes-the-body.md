---
id: a-second-press-on-the-product-door-deletes-the-body
kind: issue
title: A fast second press on Add to the product deletes the body and its copy
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
pr: 9997
---

## Finding

From the review of PR 9989, on main too. In a body's Properties, press
**Add to the product** twice, quickly, so that the second press lands on
the frame that first draws "the copy of … is in the world". The second
press is heard by **Delete and 1 dependent feature**, and the body and its
copy are gone.

Nothing on screen moves. egui gives a click to a widget's id, and names a
widget that has none by how many came before it. The new line took one
name, so every button under it took the name of the one above: the button
under the pointer had been named what `Delete` is named now.

The same cause made a press miss the button under a typed number
(`a-press-that-lands-a-typed-number-misses-the-button-under-it`).

A second case, inside one hold block: **Take out of the product** is drawn
where **Add to the product** was, under its name, so the second press took
the body straight out again.

## Fix

- What a hold block draws has names of its own, from the block's key
  (`pane::hold`), so no line renames a button in another block.
- A control that loses something has an id of its own, of what it loses
  (`widgets::losing`), so none can take a neighbour's.

## Left standing

A second press made after "Take out of the product" is painted lands on
that button, as it is drawn there. It takes the body out, which an undo
puts back. That stays: the person presses what is drawn.

## Closed (2026-12-23)

PR 9997. A hold block draws in ids of its own, and each control that loses
something has an id made from what it loses.
