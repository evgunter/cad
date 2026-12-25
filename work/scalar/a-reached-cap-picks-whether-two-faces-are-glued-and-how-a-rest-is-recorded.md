---
id: a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded
kind: issue
title: A reached cap picks whether two faces on one carrier are glued, and whether a rest is recorded as a face pair
status: open
opened: 2026-12-25
---

`docs/DESIGN.md` `[failure]`: a cap decides whether there is an answer, never
which. Two readers in `topo` take an answer where a cap left them none. Both were
found by reading, and no input is known.

- **The glue.** `boolean/glue.rs` (`Stand::Meet | Stand::Unread`) treats two faces
  on one carrier that nothing shows apart as two that meet. They are put on one
  record, where `Stand::Parted` moves neither. What can leave the pair unread:
  `CELL_DEPTH` and `CELL_VISITS` (`spline_region.rs`, a vertex placed in a spline
  face), `MAX_DEPTH` (`pieced_arc.rs`, a vertex against a spline edge), and a
  cover left loose by `STRETCHES` or `TURN_HALVINGS` (`cover/stretches.rs`). The
  same is done of a pair left unread in band, on purpose
  (`census/one_carrier.rs`, `stopped_on_a_limit`).
- **The rest.** `opposed_area` (`census.rs`) drops the region door's refusal. Two
  opposed faces whose shared area ran into `WITNESS_SEGMENT_CAP` or
  `WITNESS_CELL_CAP` (`chart_region.rs`) are then found as the touches of their
  cells, and `record_at_rest` records those and no face pair. Who reads face pairs
  (`boolean/nary.rs`, `boolean/material.rs`) sees none.

The five constants that refuse everywhere else are marked `construction` for this.
**Settled where** each reader tells a cap from a reading in band and refuses it, or
where it is shown that what it takes is the same either way. They are then caps.
