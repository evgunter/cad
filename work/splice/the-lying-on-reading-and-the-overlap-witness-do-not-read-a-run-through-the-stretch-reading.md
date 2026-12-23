---
id: the-lying-on-reading-and-the-overlap-witness-do-not-read-a-run-through-the-stretch-reading
kind: issue
title: lying_on and overlap::edge_witness do not read a run the face's boundary reaches through the stretch reading; PR 7887's final state has them share it
status: open
opened: 2026-12-02
priority: P2
cost: M
---

Found by `splice/stretch-reading`, the unit that builds PR 7887's
final state (`a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door`).
That state has four readers share one reading of a run within the band
of a face's carrier against the trim
(`topo::boolean::stretch_reading::read_run`): the off-face reading, the
face reading's windows, `lying_on` and `overlap::edge_witness`. The unit
wired the first two, and the joined end's reading (`joined_on_face`) in
place of the own-place fallback. The last two are not wired: no witness
reaches them, and each reads a different question of the run, so wiring
them changes what they answer.

## What

- **`overlap::edge_witness`** (`crates/topo/src/boolean/overlap.rs`):
  cuts each boundary edge of face `x` at the pass's meetings with `y`'s
  boundary (`FaceBoundary::located`, `Located::cuts`) and reads each
  piece at its parameter midpoint (`piece_witness`). It reads no
  meeting's stretch: a piece inside the stretch of a meeting at the
  edge's end is read at its midpoint, within the band of `y`'s boundary,
  where the placement reads it on the edge and the corner reading takes
  over. Under the ruled reading that piece is the end's, and every other
  piece is placed at a point decided clear of every boundary curve
  (outside every meeting's `Stretch::within`). Taking the end's piece
  out of the witness search would change which pieces can be witnesses
  of an overlap, so it wants a row that tells the corner reading's
  answer on such a piece from the end's.
- **`reduce::lying_on`** (`crates/topo/src/boolean/reduce.rs`): an arc
  lying on the face's carrier is read by its ends' placements once the
  boundary pass certifies its interior meets the boundary nowhere
  (`boundary_meets_circle_only_at`, `carrier_cross::boundary_crossing`).
  An end on the boundary takes its own record. Under the ruled reading
  the arc is a run within the band of the carrier, and `read_run` gives
  each piece's side (an end's stretch, then one placement per run).
  Whether the end records and the run's placement agree wherever both
  read, and which answers a `Pierce`, is the open part.

## Siblings the unit's sweep found, unmeasured

Two more readers cut a run at the pass's meetings, or take a piece the
op already cut, and place it at one point with no meeting's stretch:

- `line_runs::line_through_both_faces` (`crates/topo/src/boolean/mod.rs`),
  a tangent line in two faces: each face's `located` cuts, a station
  placed per run.
- `boolean::ops::piece_reading` (`crates/topo/src/boolean/ops.rs`), a
  piece of an edge the slit's parting decided lies on the face's carrier,
  placed at `q`.

Whether a piece there can lie inside an end meeting's stretch is not
measured.

## Owed

Each reader wired through `stretch_reading::read_run`, with a row where
its answer moves (an edge-witness piece inside an end's stretch; an arc
on a carrier with an end on the boundary and its interior placed once).
