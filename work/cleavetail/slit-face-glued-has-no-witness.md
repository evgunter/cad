---
id: slit-face-glued-has-no-witness
kind: issue
title: SlitFaceGlued's RingRun and ArcsSeparate paths have no witness; its TipUnread witness refuses where the other order of ∩ builds
status: open
opened: 2026-10-21
priority: P3
cost: M
---


Found reviewing PR 5545 (`cleave/fate-cut-ends-at-a-slit-tip`).

## What

`BooleanError::SlitFaceGlued` (`crates/topo/src/boolean/mod.rs`) is
raised on three paths, its `gap` (`SlitFaceGap`) naming which:

- `RingRun`: `join.rs` `choose_roles`, on a ring run of a cylinder's wall
  that folds back through a slit's tip (`folds_back`), closed along a
  section plane;
- `ArcsSeparate`: `join.rs` `RoleLane::resolve`, on such a run of any other
  face's ring, where `best_arc` finds both arcs
  separating a pending pair (`Capture::Separates`);
- `TipUnread`: `fate.rs` `tip_wraps`, where a fate cut ends at a corner whose two
  straight bounds leave along one ray and the loop's turns are not read:
  a curved face, a curved edge on the loop, or half-turns both ways.

No test or probe reaches `RingRun` or `ArcsSeparate`: no scene of
`a_keel_on_the_floor_subtracts_as_a_slit.rs`,
`a_ring_crossed_along_its_line_places_its_germs_apart.rs` or PR 5545's
review probes (2043 cells per ε) refuses either.

## `TipUnread`'s witness (PR 5545's second review)

The floor is `[0,4]²` with its `y = 0` side an arc (bulge 0.2),
extruded over `z ∈ [0, 1]`, less the keel trench of
`a_keel_on_the_floor_subtracts_as_a_slit.rs` over `x ∈ [1.5, 4.5]`
(open at one end). The partner is the same arc outline extruded over
`z ∈ [0, 0.5]`, flush with the floor. `x ∩ y` (partner first) refuses
`SlitFaceGlued { gap: TipUnread }`, at rest and turned, at ε default,
1e-6 and 1e-12. On main `658cad53dd` it refused
`ClassificationInvariant`. `y ∩ x` builds, so **the two orders of ∩
disagree**: the slit's tip sits in a face whose outline carries the
arc, where `tip_wraps` does not read the loop's turns.

## Owed

Read the turns across a curved edge (an arc's turn along it), so the
`TipUnread` witness builds in both orders as `y ∩ x` does; then pin
it. For `RingRun` and `ArcsSeparate`, build a scene and pin it, or show
the path unreachable and remove it. Candidates: a slit or ring in a cylinder's or cone's
face glued to a coaxial face of another solid (the curved ring lane,
and `tip_wraps` on a curved face); a slit in a planar face whose
outline carries an arc, flush with a face that the op drops.

- 2026-11-03 — moved from CLEAVE to CLEAVETAIL by `git mv` when CLEAVE closed, id and body unchanged (CLEAVE had no dispatchable row above P2 left, and CLEAVETAIL is its own tail on the same ground; Ev, in chat).
- 2026-12-23 — the two sites above are named as they stand after SCALAR's
  `a-run-that-folds-back-is-known-by-its-zero-area-and-an-errors-text`.
  Unit rows of `join.rs` reach both on hand-made rings
  (`folded_run_rows::a_run_that_folds_back_takes_the_records_order`,
  `ArcsSeparate`;
  `folded_run_rows::a_walls_run_along_a_ruling_and_back_takes_the_ties_order`,
  `RingRun`). No scene through the public doors reaches either.

## Two plain witnesses of `TipUnread` (BOXFINISH, 2026-12-25)

`wlong/11121` and `wlong/11804`, lump ∖ slab, of the generator on
`review/join-order` at f4306f3148: lumps of wedges, straight edges only.
Main at 8cbdcbd95a builds both; with PR 11263's stack both refuse
(`work/boxfinish/a-lump-less-a-slab-refuses-a-slit-tip-unread-by-how-its-unions-were-joined`).
Main refuses 26 other operations of the same seeds by this name.

**2026-12-28: both build** with a corner read by its own stretch, and no straight loop of those seeds
refuses `TipUnread` any more (the same row, closed). What still does: a curved face, a curved edge on the
loop, which the witness above has, and a second slit along the same stretch, which has a hand-built ring
and no body.
