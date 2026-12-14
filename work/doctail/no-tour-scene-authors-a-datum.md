---
id: no-tour-scene-authors-a-datum
kind: issue
title: No tour scene authors a Node::Datum: every sketch and mate in the tour sits on a body's own face or frame
status: closed
opened: 2026-12-10
priority: P1
cost: M
refs: [no-corpus-document-holds-a-datum]
closed: 2026-12-11
pr: 8979
branch: doctail/tour-datum
---


`Node::Datum` (`crates/editor-core/src/node.rs:1977`, constructor
`Node::datum` at `:3646`; D10 `[placement.datums]`) landed on
2026-11-22 (`formwords/datum`) and no document the tour builds holds
one. A search of `demos/tour/src` and `demos/wild` for `Node::Datum`
and `Node::datum` finds nothing. Every frame a tour scene draws or
mates on is a body's own face or frame.

The corpus has the same hole (`ciw/no-corpus-document-holds-a-datum`).
That row wants a corpus document; this one wants a demo, so a person
reading the tour sees a sketch plane or a mate target that is not on
any body.

**What would close it.** In order of preference:

1. An existing document scene that today places a profile or a mate
   by offsetting a body's face, or by a frame written in coordinates,
   reads it from a datum instead where that is how a person would
   write it. The assembly scenes (`demos/tour/src/assembly.rs`) and
   the face-drawn profiles are the first candidates.
2. Failing that, a new montage stop built on a datum.

If one document serves both rows, it can close
`ciw/no-corpus-document-holds-a-datum` too.

## Closed (2026-12-11, PR 8979)

Option 1: the bracket (`demos/tour/src/bracket.rs`) sets up its trim
plane `x + y = 2.75`, which lies on no face of the part, as a
`Node::Datum` on the extrude's own space, and `Node::Split` reads the
datum's xy. It does not close CIW's `no-corpus-document-holds-a-datum`:
the bracket is not a corpus document. The same corner-read idiom left in
impeller and diefillet is filed as
`a-frame-built-from-corner-reads-where-a-datum-reads-naturally` (P3).
