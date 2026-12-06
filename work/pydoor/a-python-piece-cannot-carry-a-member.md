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
- `Doc.pieces` (`py/doc.rs` `fn pieces`) maps every piece through
  `of_edge`, so it raises for a profile with any repeated loop.
- `Doc.piece` (`fn piece`) goes through `ProfileProgram::piece`. That
  refuses with `StepHandleError` `member_not_one` when the loop is drawn
  under several members.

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
