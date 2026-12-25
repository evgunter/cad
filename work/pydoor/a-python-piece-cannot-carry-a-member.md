---
id: a-python-piece-cannot-carry-a-member
kind: issue
title: A Python Piece cannot carry a member, so Doc.piece and Doc.pieces refuse a repeated piece
status: open
opened: 2026-12-06
priority: P2
cost: M
---


A profile piece's name now carries the member of the block that drew it
(`a-profile-piece-name-carries-its-member`, PR 8505:
`ProfileEdgeRef::Piece { step, role, member }`). The Python `Piece`
(`crates/pncad-py/src/py/step.rs`, `struct Piece`) holds only `step` and
`role`, so `Piece::of_edge` refuses a piece with a non-empty member with
a `ValueError`. Two doors are affected once a block exists:
- `Doc.pieces` (`py/doc.rs:1179`, `fn pieces`) asks
  `ProfileProgram::pieces`, which resolves the program with no
  document. A block's members only a document lists, so a profile
  holding one refuses there, `ProgramRefusal::Unlisted`, raised as a
  `ValueError` "has no pieces under the current values", before any
  piece reaches `of_edge`. Past that, `of_edge` refuses every piece a
  member drew. The read side needs the pieces read with the document
  listing the members: editor-core's `ProfileProgram::pieces_listed`
  (`program.rs`, crate-private, what `coincide`'s `bounds` reads) is
  that reading, with its refusal dropped.
- `Doc.piece` (`fn piece`) goes through `ProfileProgram::piece`. That
  refuses with `StepHandleError` `repeated_loop` for a block's loop.

The write side is scheduled (`python-writes-each-k-around-a-loop-or-a-run`).
No row schedules the read side, which needs:
- a `Piece` that carries its member, and its `str()`/`==`/hash;
- `Doc.pieces` over a repeated loop;
- a way for `Doc.piece` to name one member's piece. The kernel half of
  that is REPEAT's
  `a-selection-cannot-name-a-repeated-piece-by-an-index-expression`.

Until a block exists, none of this can be reached, and the
`ValueError` arm of `of_edge` has no test. Python cannot build a piece
with a member yet. A Rust test in `py/` would compile only under the
`python` feature, which CI only clippies (`ci.yml`) and never runs, so
the first test belongs with the first block.

- 2026-12-24 — A loft's match reaches it too (`loftmatch/match`): a
  `LoftStrutEnd` names a side by a `Piece`, so Python cannot write a strut
  that ends on a repeated block's side. The document can.
