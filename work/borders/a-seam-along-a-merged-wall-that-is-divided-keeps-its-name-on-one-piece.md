---
id: a-seam-along-a-merged-wall-that-is-divided-keeps-its-name-on-one-piece
kind: issue
title: a seam edge along a wall that two cuts made keeps its name on one piece when the wall is divided, and a selection of it carries over silently
status: closed
opened: 2026-12-25
closed: 2026-12-29
priority: P1
---

**Closed 2026-12-29**: a seam that shares its line with another edge states its
ends, whatever that edge is named for (`names/shared_lines.rs`), so neither
part has the name of the whole, and the refusal offers both. The case above and
the one-tool case below are rows of
`crates/editor-core/tests/a_divided_thing_leaves_its_name.rs`.

**A silent wrong answer, on main too.** Found by the fuzzers of PR 10961's
review, and run on main `479652a58`:

- A plate 12 × 4 × 0.5 with a round hole at `(3, 3)`. Two box tools whose left
  walls lie in one plane, `x = 7`, cut its right end: the first for `y` in
  `0..1`, the second for the whole of `0..4`. The top edge at `x = 7` runs
  over `y` in `0..4`, and is selected.
- The hole's tool is slid to `(7, 3)`, by its value alone. The edge is in two
  now, `0..2.8` and `3.2..4`.
- The selection resolves to `0..2.8`. It should refuse, as an edge that is
  divided does (names README N1). One cut by both tools reads the same.

The sibling of this for a face is `work/borders/a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part.md`.

**Why.** The edge is a seam, named for its two parents (N2). Whole, its sides
are the top and `Merged` of the two tools' walls. Divided, one piece lies along
the part of the wall that both tools made and keeps that name, and the other
along a part that the second tool alone made, so its side is that wall. Two
names, each on one edge, so neither takes `Ends`. The two **faces** do take
`Borders`, and a selection of the wall refuses rightly: a seam's side cites
the parent without the qualifier (N3, "A seam's side is the parent").

**The wall need not be `Merged` before the edit.** Where the edit itself
brings a coplanar cut, the whole edge lies along one plain wall, and once it is
divided the piece whose wall is still plain keeps the name. The second review's
oracle, run again on PR 10961's `1e208942b`, printed 19 seams that moved to one
piece, of both kinds.

**How far it reaches.** On main it takes an edit that renames nothing below the
seam, such as a value. An inserted cut renames the seam's sides, so the
selection refuses. Once PR 10961 passes those names on, an inserted cut reaches
it as well. The review's first fuzzer, run on that PR's head over 2,000 recipes
and 4,200 edits (not all distinct), found 11 such answers among 783,307
selections that resolved.

**The question.** A seam's name has to say that the edge is one of several
where its line was one seam and is in pieces with other sides. One way is to
group the seams of one line whose sides share a member face, and to qualify
each by its ends (`EdgePieces`), as pieces of one seam are. That renames seams
beside a partly merged wall, and N3's sentence on a seam's side has to say so.

## Read 2026-12-26 (nothing run)

What `EdgePieces` does now (`crates/editor-core/src/names/emit_topo.rs`): it is
keyed by the finished name, and `name_edge_pieces` is handed one group of edges
under one base at a time. Grouping by line across two bases, as the question
above suggests, therefore has to happen before that call, where the groups are
made. The means to give a lone piece its ends exist: `name_edge_pieces` takes a
`Lone`, and `Lone::Piece` asks for the qualifier. In the pass that names both
sides of a split, a base that starts with `RoleSeg::Seam` or `RoleSeg::Merged`
is given `Lone::Whole`, so that pass has the same choice to make.

## A document with one tool (2026-12-26, from BOXFINISH)

A bar 5 long and 2 wide, with a step at height 1 over `x` in `4..5` and a V-groove from below at `x = 2`, trimmed by one box to height 1. The trim's face and the step's top are one merged face, and its whole front edge is filleted. Deepening the groove from 0.8 to 1.0, by its value alone, parts the face at `x = 2`. The half beside the step keeps the merged side and the other half has the trim's alone, so **the fillet now runs over `2..5` only, and nothing refuses**.

Before the cure of `which-operand-faces-a-booleans-face-holds-follows-how-the-operand-was-written` both halves were named for the step, wrongly, and so the same edit refused, or panicked where the box stops at the step.
