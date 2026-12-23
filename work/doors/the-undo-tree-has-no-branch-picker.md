---
id: the-undo-tree-has-no-branch-picker
kind: issue
title: The undo tree has no branch picker, so a branch left by an undo and an edit cannot be reached from the viewer
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## What

GUI-6 (`crates/viewer/GUI-DESIGN.md:249`). An edit after an undo mints a
sibling, so the old branch is kept, but the viewer offers no way back to
it.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

The viewer lists the branches and opens one.
