---
id: a-clearance-reports-sides-name-no-piece-of-a-copy
kind: issue
title: A clearance report's sides name a picked piece as the whole copy's body 0
status: open
opened: 2026-12-26
priority: P1
cost: M
design: true
refs: [a-clearance-over-a-pick-is-confirmed-on-the-whole-copy]
---


A clearance seat that reads a pick (one piece of a placed copy) is
reported by its node and output body alone, `(copy, 0)`, so a report
cannot say which piece a side is. Since
`a-clearance-over-a-pick-is-confirmed-on-the-whole-copy` closed, every
reader inside the evaluation reads the piece: the seat
(`measure::ClearanceSeat::pick`) carries the pick's path, the `f64`
rebuild reads the piece by it (`eval/wire.rs`, `Witnessing::bodies`,
through `piece_reached`), and two seats are one body only where their
paths agree. The report's public sides do not carry it.

**What reads the sides** (census, 2026-12-26, on `origin/main` at the
branch point of `clear/a-pick-is-its-own-seat`):

- `clearance::Witness::sides`, `clearance::SideChangeWitness::sides`
  and `ClearanceRefusal::Engine::sides` (`crates/editor-core/src/clearance.rs`),
  public fields of type `[(RecipeNodeId, u32); 2]`, written by
  `clearance::verdict_of` and `wire_clearance`.
- `ClearanceRefusal`'s `Say` impl, which names a refusal's face as "body
  `i` of" its node: `p1` and `p2` of one copy both read "body 0 of" the
  copy.
- `pncad::analysis::{PairOfPoints, BuriedPoint, SideChange}::bodies`
  (`crates/pncad/src/analysis.rs`), `Copy` structs that copy `w.sides`.
  A reader that draws the pair by reading `bodies` reads the whole copy's
  body 0, where the witness's face keys (keys into the piece's own
  arena) name other faces. The pair's points are right; its faces, read
  that way, are not.
- `crates/viewer/src/nodes.rs` `faces()` is such a reader in the tree: it
  pairs `pair.bodies[i]`, `(copy, 0)`, with the piece's `FaceKey`, and
  `pair()` is read at `nodes.rs:990` and `1132` and
  `pane/status.rs:1736`. On `two_bolts` one face of `p2` is `1v1` in the
  piece and `13v1` in the copy, so a viewer highlight of a `p2` witness
  names the lower bolt's face (found by the review of PR 11644). Since
  PR 11644 these pairs answer where they refused or panicked, so the
  wrong name is reached more often. Of the options below, a reader can
  find the piece's arena under 1 and 3; under 2 only if it resolves the
  pick.
- Crate-private: `clearance::RebuildRead::sides` and
  `Witnessing::read`, which key a verdict to the rebuild's content key
  at the node. The copy's key covers its pieces, so these need no path.
- Not a reader of a pick: the engine door's `clearance::Selection { at,
  body, faces }` addresses node outputs only, and has no way to name a
  piece.

**Options** (a design choice, so not taken in the closing PR):

1. **Widen the address**: a public `ClearanceSide { at, index, pick:
   Option<Arc<[VarId]>> }` in all three fields. Exact, and a report can
   be read back to the piece. pncad's three structs lose `Copy`, or
   carry a form of their own.
2. **Name the piece by its pick variable**: `(RecipeNodeId, u32,
   Option<VarId>)`, the outermost pick the seat reads through. `Copy`
   stays, and the words can say the user's own name (`p2`). Two picks
   with one path name one piece twice, and a seat that reads a pick
   through a source names the pick, not the source.
3. **A parallel field**: keep `sides` and add `picks: [Option<Vec<VarId>>;
   2]` beside it on each. No reader of `sides` changes; a reader that
   needs the piece must know to look.
4. **Encode the pick in the index**, as `pick_of` returned until that
   PR (`u32::MAX - ordinal`, read by nobody, removed there). Breaks
   "which of its output bodies" for every reader, and two picks with one
   path differ. Listed for completeness.
