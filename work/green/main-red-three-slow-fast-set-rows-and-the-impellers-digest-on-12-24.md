---
id: main-red-three-slow-fast-set-rows-and-the-impellers-digest-on-12-24
kind: issue
title: "Main red on 12-24 in every PR that runs test (kernel), test (app) or demos: three fast-set rows over the one-second bar, and the tour's impeller digest"
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Read off the hosted runs of PRs 10839 and 10840 (runs 51680460941 and
51680462686, main at `729711c149`). Neither PR changes a line of Rust.

- **`test (kernel)`**: `topo loop_winding::wall_rows::an_island_a_movement_turns_over_refuses_naming_its_two_edges`
  costs 1.6 s alone, over the 1.0 s that `scripts/check-fast-set-times.py` holds.
- **`test (app)`**: `editor-core::all a_gather_records_its_gate_once_at_every_taker::a_slab_sliding_across_an_angles_leg_certifies_past_the_angles_reach`
  and `…::a_pin_slid_out_of_a_notch_turns_a_reading_and_is_not_parted` cost
  7.3 s and 7.1 s alone. PR 10876 has since changed the first; its time after
  that is not read.
- **`demos (tour + wild)`**: `impeller::tests::the_impellers_product_is_the_hand_written_rings_bit_for_bit`
  is pinned to stop on `(4614309978810060333, 6501090659911577601, 108)` and
  now reads `(4614309978810060332, 8480486460173044205, 108)`: the volume is
  back on the ring's own bits and the points' digest is a third value. The
  merge that moved it is not traced.

**Done** when each slow row is faster or in the slow set, by whoever knows what
it proves, and the impeller's pin follows a traced cause.
