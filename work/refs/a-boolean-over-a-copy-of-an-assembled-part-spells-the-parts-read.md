---
id: a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read
kind: issue
title: A boolean over a copy of an assembled part spells the part's read in the host's own level
status: open
priority: P2
opened: 2026-12-24
---

Found by the random comparison of PR 10367: seed 61, with `STEPS=10`, of
`crates/editor-core/tests/review_a_10367_differential.rs` on the branch
`ux/review-copys-names-tests-a`. It is there on main before that PR.

A boolean over an assembled operand runs on each piece
(`crates/editor-core/src/eval/wire/distribute.rs`), and names each
piece's entities by the piece's read (`names::name_assemble`). A piece
that came through an instance has `through: Some(instance)`
(`eval/carry.rs`, `Carry::through_part`), and its `read` is then a
variable of the **part**. So a subtract, node 90, of a tool from an
instance of a part that assembles two bodies names a cap of the copy

    [90: From { read: 28, of: [17: Cap(Start)] }]

where 28 and 17 are both the part's. The instance is not in the name.

- Where the host minted a variable 28 too, the level reads as one read at
  the host's own node (`ReadIn::within` in `src/doc.rs`), and the cap as
  the host's. What follows is by reading, and was not run: the doors hold
  the cap to the host's log, so a delete or a reshape of the host's node 17
  can be reported to strand it, and an inline of the instance does not
  land it.
- An assembly of the host's that reads the host's own variable 28 gives
  the same spelling for its own cap. So the spelling alone cannot say
  which it is, and no reader can put this right: the name has to hold the
  instance's read, as the name of a cap of an unassembled copy does.

The fix is in the naming, so it changes the names of saved documents that
select on such a boolean. The product's own census names its pieces the
same way (`product.rs`, `census_of`, `member_view(pieces.by, piece.read,
..)`), and changes with it.

## What is left (2026-12-26, PR 11250)

An instance marks every name of its copy, so what such a boolean **keeps** of
the copy is spelled `OfPart(instance, From { read, of })`, with the part's read
under the mark. What the boolean itself **makes** is still keyed by the piece's
bare read, at the host's own level (`names::cut_piece_view`, `KeyMinted`), and
so is every name of an intersect of one. `Pieces::spelled`
(`crates/editor-core/src/eval/mod.rs`) is the way to say the piece with its
marks. The product's own census is settled: it reads the marked spelling.
