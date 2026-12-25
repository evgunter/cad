---
id: a-copy-trails-its-body-by-an-edit-during-a-drag
kind: issue
title: While a value is dragged over a slow operation, a copy of its body is drawn an edit behind the body
status: parked
opened: 2026-12-24
priority: P3
blocked_on: [a-drag-draws-nothing-while-a-run-takes-longer-than-a-frame]
---

## What a person sees

GQ6 (`crates/viewer/GUI-DESIGN.md`) shows the newest body that a node has
finished while a newer one is worked out. During a drag over an operation
of a few tenths of a second, the operation's own body follows, a step
behind. A copy of it does not: the copy is worked out only for the newest
document, which is not in yet, so it stays where it was until the drag
rests.

## The design that both designers of the fork agree on

What reads a finished older result is worked out for that older document
too, beside the newer run, with at most one older document carried this
way and never two edits in one body. **The older chain never delays the
newer one**: a node runs for the older document only while its newer
input is not in, and never ahead of newer work that is ready. "Finished"
includes the triangles, since the index worker drops an answer that is no
longer wanted as well.

It only makes a held picture newer, so it changes no rule, and it was
left out of the first version for that reason.
