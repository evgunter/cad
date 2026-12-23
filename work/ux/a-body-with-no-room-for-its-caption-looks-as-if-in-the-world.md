---
id: a-body-with-no-room-for-its-caption-looks-as-if-in-the-world
kind: issue
title: Where several spaces are drawn, a body whose caption finds no place looks as if it stands in the world
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
refs: [nothing-says-which-space-a-body-stands-in]
---

## Finding

The picture captions each space it draws that is not the world, under
the bodies standing in it. A caption has one place, and where that is
taken, or would read as another body's, it is not drawn
(`crates/viewer/src/pane/captions.rs`, `place`). Where several spaces are
drawn, some are then captioned and some are not, and a body with no
caption beside one that has one reads as standing in the world.

Driven by the reviewer of PR 9818: four blocks in a row, each in its own
space, at the opening view. Only the third is captioned, so the other
three look as if they are in the world. A selected body's Properties say
its space either way.

A stand-in whose caption finds no place is said in a line in the
viewport's corner (`viewport.rs`, `stand_in_line`). A space has no such
line.

## What is to be decided

What a body with no room for its caption shows instead. The caption's
one place stands as ruled in PR 9818: it does not jump to a second one.
