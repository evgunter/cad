---
id: a-blend-says-each-unread-touch-beside-an-overlap-it-found
kind: issue
title: A blend says each unread touch beside an overlap it found, where the assembly's finding answers for them
status: open
opened: 2026-12-26
priority: P3
cost: E
---


## Finding

`fillet(p ⊔ q)` and `fillet(p) ⊔ q`, where the fill overlaps `q`, both say
the overlap once. Beside it the blend also says every touch of the two that
its gate did not read, or read and did not record
(`topo::MadeRead::unread`), and the assembly says none: there the overlap's
finding answers for the touches beside it. The gate that reads what the
blend made is not told of the overlap, which the blend's own reach finds
(`crates/topo/src/validate.rs`, `validate_made`, hands `made.added` on as it
stands), and so it cannot set those touches down to it.

Two scenes of `crates/editor-core/tests/a_blend_over_an_assembly_is_each_pieces_blend.rs`,
which allows the difference beside an overlap and nowhere else:

- a block under an L's fill up to its trimline, by a round: 8 pairs unread
  beside the overlap, none at the assembly;
- a square block down a square pocket, the pocket's upright edges chamfered
  past the block's own: one unrecorded touch for each corner beside the
  overlap, none at the assembly.

It is a surplus of words and no silence.

## Done when

- The blend's findings beside an overlap it says for certain are the
  assembly's, and the suite holds a round to that too.
