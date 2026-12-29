---
id: a-draft-into-another-piece-refuses-where-the-rule-says-an-overlap
kind: issue
title: A draft that leans a wall of one piece into another refuses Interfere where the rule says an overlap
status: closed
branch: bypiece/draft-by-piece
pr: 11330
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: H
---


## Finding

A draft turns a wall about its neutral line, so on one side of the line it adds
material. Material that an operation adds to one piece and that overlaps
another is a finding and no refusal (`docs/DESIGN.md` `[topology.tiers]`). The
draft refuses `Interfere` instead.

Two blocks `[0, 1]³` and `[1.05, 2] × [0, 1]²`, assembled; the wall at `x = 1`
of the first drafted by 0.2 about the plane `z = 1`, so that its foot leans
0.2 out and 0.15 into the second. `draft(p ⊔ q)` refuses, and `draft(p) ⊔ q`
builds and says the overlap. The probe is `a_draft_into_another_piece_says_so`
on `bypiece/review-11151-295fb1c4`
(`crates/editor-core/tests/review_11151_probes.rs`).

## Owed

The draft reads its self-interference within a piece, reads the cells it made
once against the other pieces, and states the material it adds
(`topo::AddedMaterial`) as the blend does.

## Read 2026-12-26 (nothing run)

Where the refusal comes from, and what the draft lacks (`crates/topo/src/draft.rs`):

- `faces_stand_apart` takes its faces from `Scope::whole(staged)` and returns
  `Interfere` for any pair with a changed face that crosses. It has two lanes,
  planar pairs (`shell::walls_cross`) and a changed wall against a curved face
  (`clearance::embedded`), and neither compares solids. Both need the
  within-a-piece restriction, and the second can also refuse
  `InterferenceUncertified` against another piece.
- `draft_faces_at` ends in `T::finish`, not `finish_made`, so today it hands
  the gate no `Made` and `Drafted` has no `MadeRead` to return.
- The blend's model is `added_material` in
  `crates/sweep/src/blend/surgery.rs`. It starts from a list of neighbours its
  band's reach already found (`super::reach::Neighbour`), and then looks for a
  corner or edge middle of the other piece in the added material. The draft
  has no such list; the pairs `faces_stand_apart` meets across two solids are
  likely the nearest thing to one. They would not show a piece that the
  added material swallows whole, whose skin crosses no wall.
- `shells_nest`, which runs next, is a third reading over the whole body. It
  asks one vertex of each shell against every other shell, before and after,
  and refuses `Passes` or `PassEachOther` where the answer changed. It
  compares no solids either, and its doc rests on the faces being apart, so
  it needs the same restriction. Its change of side is what would show a
  swallowed piece.

## Closed

The draft asks its self-interference within one solid, reads what it made
once against the others, and says an overlap of the material it adds
(`crates/topo/src/draft/added.rs`). The rows are
`crates/sweep/tests/draft_beside.rs` and
`a_draft_leaning_into_another_piece_builds_with_a_finding_of_its_own`
(`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`). What a small
dip into a curved piece still leaves undecided is
`work/bypiece/a-draft-that-dips-a-little-into-a-curved-piece-is-said-undecided.md`.
