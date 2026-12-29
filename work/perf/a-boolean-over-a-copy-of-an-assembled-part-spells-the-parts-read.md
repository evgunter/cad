---
id: a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read
kind: issue
title: A boolean over a copy of an assembled part spells the part's read in the host's own level
status: closed
priority: P0
opened: 2026-12-24
branch: perf/names-pass-through-what-continues-a-body
pr: 12310
closed: 2026-12-29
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

It is a live wrong answer, hence P0. Both reviews of PR 11250 ran it, and main
does the same:

- **An intersect carries a selection over in silence.** `Intersect { copy A,
  tool }`, where the part is a `⊔`, re-pointed at copy B of the same part: the
  names have no mark at all, so each of them resolves on B (122 of 122 names,
  and 148 of 148 where the part's piece is a copy too). The face selected is
  then another face, and nothing says so.
- **It can leave a document that no save takes.** Of the intersect's edges, 59,
  once selected, give a document that `persist::save` refuses, since the name
  spells a read that this document never minted. A cut has 8 such edges.
- **Three cuts through one panic.** Take a part that is a `⊔` of two copies of
  one part, itself a `⊔` of a plate and a copy of a plate with a hole. Cut an
  instance of it by one round tool, then the result by a second, then by a
  third, each through both copies. The third cut reaches
  `unreachable!("... carried a name twice")` in `product.rs`. After two, 8
  names are ties. The walls are keyed by the innermost read alone, which the
  two inner copies share, so one name says two walls.

**The panic needs no instance, and two cuts are enough** (2026-12-29, run on PR
11250's branch). In one document, let `u = ⊔(plate, a moved copy of the plate)`
and `v = ⊔(u, a moved copy of u)`. Cut `v` by a bar through both copies, and the
result by a second bar. Reading the product of that reaches the same
`unreachable!`. Over an instance of a part whose product is `v` it is the same.
One cut builds, and so do up to four intersects.

The cause: what a cut makes of a piece is keyed by the piece's read
(`names::cut_piece_view`, called in `eval::wire::distribute::assembled`), on the
piece's own table alone. A piece that is an assembly holds pieces of its own, in
its carry, and their tables stay as they were, without the outer key, though
`Pieces::by` says `None`, that they are spelled as the holder's. The next cut goes
down to those inner pieces and names from their tables, so the wall that the
first cut left on the plate of each of the two copies of `u` has one name.

## The unit (2026-12-29)

**Letter M, tier DUAL**, decided before any draw: a name on the wrong copy is
silent. PERF does it, after PR 11250, on a branch of its own.

What it makes true is N1's sentence
(`crates/editor-core/src/names/README.md`): whatever a cut, a piece of a union
or an intersect makes or keeps over a piece of an instance's copy says which
copy it is on.

**How a name says the piece.** A segment of its own, put after the read that
the tool's entity came in by: the way from the operand to the piece, each step
an instance gone in through or a member's read. It is put on once, at the
innermost piece, and only on what comes from the other operand alone, since
what is the piece's own says the piece already. So a cut of a cut says no
second way, and a boolean of plain bodies is named as before.

Weighed against it: `Borders` over the walls of the piece that the tool meets,
which needs no new segment. It lost, since an edit elsewhere on the piece
renames the wall, and two pieces that are copies can tie.

## Done (2026-12-29)

`[cut: From { read: tool, of: wall }, OnPiece([way])]`, with the way as said
above. The panic's cause is gone by shape: every piece of a boolean's result,
at any depth, has the names that the result has for it, and nothing keys them
again on the way up. An intersect is keyed as a plain one is, by its own read
of the operand. A family that a list takes whole says which member too, where
one wall on two members was a tie.

The rows are in `crates/editor-core/tests/names_on_a_piece.rs`. The first three
are the recipes above, and were red first.

What is left is on rows of its own:
`work/refs/a-cut-of-a-union-of-one-list-names-nothing-as-the-union-does.md`, and
N1's *Not yet* on a list's member, which a step says by the read that listed it.
