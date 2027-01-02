---
id: a-pattern-of-a-loft-edge-misses-its-pieces-where-it-turns
kind: issue
title: A pattern of a loft's seam or rim (seg(tag(LoftSeam))) misses the pieces the kernel cuts it into where its crease turns, since a Fragment does not say who asked for the cut
status: closed
opened: 2026-12-26
priority: P1
cost: M
branch: reads/loft-edge-that-turns
closed: 2027-01-02
---

Found by the lane that closed
`an-exact-length-selector-misses-a-loft-walls-sub-arc-pieces`, from reading.
It is not yet pinned by a test.

**What happens.** A loft ends a seam or a rim where its two faces turn from
convex to concave (DESIGN `[topology.conventions]`). The pieces are named as
any edge's are, `[LoftSeam(..), Fragment(Ends(..))]` (`Runs::pieces`,
`crates/editor-core/src/names/emit_sweep.rs`). So `seg(tag(LoftSeam))`, which
reads "every seam of this loft", misses each seam that turns, and
`seg(tag(RimEdge))` each rim that does. Nothing says so but the guide's *Not
yet*. These are parts of the same edge, so the principle in
`names/README.md` (N1, "A pattern that names a loft entity's whole matches
its pieces") reaches them, as it does `SubArc` and `Between`.

**Why they were left out.** `Fragment` is also what a cut that the author did
ask for writes, at a boolean or a split, and the segment does not say which
it was. Exactness is relied on there: a pattern of `SectionEdge` alone means
the section lines that nothing divides, and
`crates/pncad-py/tests/test_north_star.py` counts them so, apart from
`[SectionEdge, Fragment]`. PR 10996 also ends a boolean's seam where it
turns, so the two will meet on one edge.

**The question to settle first**: should a pattern leave out

- only the ends that a turn makes, which needs the name, or the piece's two
  `Ends`, to say that a turn cut it. An end that is a `Turn` of the edge's own
  line says that today for a loft, but a middle piece of an edge that is also
  cut by a tool has one end of each kind;
- or every `Fragment`, so that a pattern of a thing always matches its
  pieces, and "undivided" needs a form of its own?

**Settled for seams and sets of flush edges** (2026-12-29,
`work/borders/a-divided-face-or-edge-leaves-its-name-on-one-piece.md`): a
pattern of one finds each stretch of it, since such an edge states its ends
wherever another shares its line, divided or not
(`RoleSeg::left_out_after`). What is asked here is about the rest: a loft's
seams and rims, and section lines.

**Where.** `RoleSeg::left_out_after` (`crates/editor-core/src/names/role.rs`) is
the one place that says what a pattern may leave out, by `RoleSeg::is_piece` and
the segment before, and `fits_in_order` (`names/select.rs`) reads it.

**Done when** `seg(tag(LoftSeam))` on a loft whose seam turns selects the
seam's pieces, and the *Not yet* is gone from `names/README.md`,
`docs/guide/selecting.md` and the Python binding.

## Closed

**A pattern leaves out the ends that the kernel made by itself, and not a cut
that the author asked for.** The first of the two answers, and no name had to
change: a turn's vertex is named at the operation that made the edge, after the
edge, and a later cut's is named at the cut. So a piece is the kernel's own
where one end is a turn of its edge and the same operation made the other
(`StableName::leaves_out`, `names/role.rs`). It reads the whole name, since the
segment alone does not say whose line its ends are on.

- **A piece with an end of each kind** is not matched. Both parts of a plain
  seam leave the selection once it is cut, and so do both parts of the piece
  that a cut reaches on a seam that turns. The pieces that it does not reach
  stay. So a cut takes out the same thing on both, what it cut.
- **Which edges turn.** A seam, and the edge between two slabs of a loft
  (`LoftSectionEdge`). A cap meets its wall at less than a half turn
  everywhere, so a `RimEdge` does not, though this row says so.
- **A boolean's seam** that ends where it turns needs nothing here. `Seam`
  already finds every stretch of itself.
