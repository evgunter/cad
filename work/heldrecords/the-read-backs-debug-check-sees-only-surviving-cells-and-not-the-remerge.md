---
id: the-read-backs-debug-check-sees-only-surviving-cells-and-not-the-remerge
kind: issue
title: The parting's read-back check sees only cells that survive part_riders, and nothing checks the remerge
status: open
opened: 2026-12-08
priority: P3
cost: M
refs: [the-partings-read-back-leaves-a-lineage-it-does-not-follow]
---


Found by the delta review of PR 8744 (`heldrecords/lineage-read`,
head 91da300ad), 2026-12-08.

## What

`ReadBack::debug_every_cell_reads_back` (`crates/topo/src/boolean/ops.rs`)
runs under `debug_assertions` at `part_riders`' entry and at its two
returns. It walks the live cells only, so a mint read mid-loop and
killed before the exit is not seen.

- **Demonstrated.** With `read_back.minted_edge(piece)` dropped (the
  original stage-1 defect), only
  `a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face`
  panics. Of the four witnesses that exposed the defect, three stay
  green: `pi_seam`'s dome-sunk and tube-through-the-dome's-base rows,
  and `a_tube_ending_on_a_ball::the_probe_family_ships_no_wrong_body`.
  The typed `LineageUnread` still guards them.
- **By inspection.** No check runs after `merge_after_parting`'s merge
  and `join_stage`, so the remerge is unchecked. `finish_fallback` has
  no parting and no check.

## Smaller points from the same review

- The check panics in debug builds only, so for the same defective
  body a release build builds, or refuses `LineageUnread` only where a
  rider reads the cell.
- No `should_panic` row pins that the check itself can fire. The
  `part_riders` unit tests in `slit.rs` drive the identity reader, so
  the check's face arm cannot fire there.
- The name says "every cell". It skips vertices, and lets an edge that
  reads `Minted` pass.
- `output_input_end` is still `pub(super)`, and `ReadBack`'s `read`
  field is reachable anywhere in `ops.rs`. So "every read after the
  parting goes through `ReadBack`" holds by convention, not by type.
- The pipeline and fallback blocks (`ops.rs` ~1384-1422 and ~9083-9120)
  are still two near-verbatim copies.

## Owed

Check the remerge's output too, and pin that the check fires, or say
why a transient mint needs no structural check beside `LineageUnread`.
Optionally close the reader's visibility to `ReadBack` alone.
