---
id: a-tessellation-linked-to-no-solid-refuses-beside-the-files-solids
kind: issue
title: step-import: a tessellated body beside a file's solids, linked to none of them, refuses, though it may be a copy of one
status: open
opened: 2026-12-26
priority: P2
cost: E
---

## What

An exporter may write a part twice, as a B-rep solid and as a tessellation
of it. `said::unread` (`crates/step-import/src/entities/said.rs`) reports the
tessellation where the file links it to the solid: `TESSELLATED_SOLID`'s own
link, or a link on every one of its faces. **Linked to none, it refuses** as
`UnsupportedEntity`, naming the tessellated body: nothing says what it is
of, and it may be a body that the result lacks.

The doubt is whether a real exporter leaves the link out of a copy. No
committed file has a tessellated body, so no evidence stands either way.
A file that refuses so, and whose tessellation is of its own solid, is that
evidence.

## What would close it

Such a file, with its writer named. Then read what else ties the two: the
two representations may be of one product definition, or equated by a
`SHAPE_REPRESENTATION_RELATIONSHIP`. Neither says by itself that the
tessellation adds no body, so the coordinates may have to be held against
the solid as well.
