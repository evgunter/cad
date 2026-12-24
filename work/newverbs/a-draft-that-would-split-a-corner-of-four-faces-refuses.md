---
id: a-draft-that-would-split-a-corner-of-four-faces-refuses
kind: issue
title: A draft that would split a corner of four faces or more refuses
status: open
opened: 2026-12-24
priority: P2
cost: H
---

Four planes meet in one point only if they are chosen to. Where a corner
of the body has four faces or more, drafting some of them moves their
planes off the point that the others meet in, and `topo::draft_faces`
refuses (`DraftError::Corner` with `CornerFault::Splits`,
`crates/topo/src/draft.rs`). A square pyramid drafts whole by one angle,
and one side of it alone refuses
(`a_vertex_of_four_faces_moves_whole_or_refuses`,
`crates/sweep/tests/draft_plane_walls.rs`).

**DR2 of `docs/DRAFT-DESIGN.md` does not hold there.** It says that on an
all-plane body a draft changes no topology and every key survives. The
drafted body exists at such a corner, but in it the one vertex is two or
more, with short edges between them, so some of its keys are new and need
names. Serving it is therefore not a wider solve: it is a surgery with
birth rows, and DR2 and DR5 have to say what those are called.

P2 and not the P1 of a disclosed gap, because no part that wants it is
known yet. An offset has the same corner and refuses it too
(`ReplaceFaceError::TogetherCorner`, `crates/topo/src/offset_together.rs`),
so one surgery would serve both.
