---
id: python-cannot-name-a-piece-of-a-blocks-member
kind: issue
title: pncad-py: a revolve's axis cannot run along a piece of a block's member
status: open
priority: P3
cost: M
opened: 2026-12-24
---

`Piece.drawn()` (`crates/pncad-py/src/py/step.rs`) writes an empty
`member`, and a `Piece` holds none, so `Pose2Def.along(piece)` can name a
piece only of a loop drawn whole. The kernel takes a piece of a member of
a block ("for each i in n: a loop"): `DrawnPiece::member`, held by
`a_piece_of_a_blocks_member` in
`crates/editor-core/tests/review_10323.rs`. A document whose line does
run along one cannot be read back as a `Pose2Def` either:
`Piece.of_drawn` goes through `of_edge`, which has no member to answer.

What to settle: how a piece says its member in Python (the index's value,
as `profile.member` reads elsewhere), and then both directions through it.
