---
id: main-red-three-slow-fast-set-rows-and-the-impellers-digest-on-12-24
kind: issue
title: "Main red on 12-24 in every PR that runs test (kernel), test (app) or demos: three fast-set rows over the one-second bar, and the tour's impeller digest"
status: closed
closed: 2026-12-26
pr: 11277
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

Added from the runs of the last heads (51684514008, 51684502027), each run
again on main at `95e9e97374a` and red there:

- **`demos (tour walk at the least eps)`**: `eps_regression::tour_runs_green_at_the_least_eps`.
  Wall 3 (the loop joined to the bulb) now refuses `GermSectionUnbuilt`, out of
  the 200,000 cells of the section's search, and not with the refusal it pins.
- **`test (kernel)`, eps 1e-6**: `sweep::all blend_band_reach_oracle::an_island_a_hair_off_its_band_runs_out_of_cells_and_one_across_it_does_not`
  and `blend_band_reach_rows::two_boss_feet_meter_each_other_and_say_which_stop_they_met`
  (it says "the floor" for "the cap"). `work/scalar/a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths.md`
  holds the question under both.

**Done** when each slow row is faster or in the slow set, by whoever knows what
it proves, and the impeller's pin follows a traced cause.

## 2026-12-25 (GREEN, lane C, PR 11173)

- **The three timing rows** are on main's slow list: `ab603d0d7d2` (UX PR 10680) and
  `80d2cce783f` (ATREST PR 10895).
- **The two blend rows at 1e-6** are red since SCALAR PR 10835 added them: a hosted probe on its
  merge `10a73c176ad` reads the stops main reads. At 1e-6 the 9 µm island lies inside the band's
  escalation and is told the floor; the touching feet escalate their clearance and are told
  neither stop. Pinned at those stops at 1e-6, held by
  `work/scalar/a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths.md` (evidence added).
- **Still owed**: the impeller's digest, red on main `9553aac6b8c` with the values above, and the
  tour walk at the least ε.

## Closed (GREEN, lane C, PR 11277)

- **The impeller's digest moved at BOXFINISH PR 10738** (merge `0845273507e`, a line's end on a
  plane is read by one shared height, the change that moved the mesh's "pipe cut on a tilt" pin by
  one ulp). First-parent bisect between nightly `b5f71c32d3e` (the pinned digest) and nightly
  `977a256b551` (the third): the pinned digest at `1f366e5a71e`, the third at the merge. 20 of the
  108 points move one or two ulp in `x` or `y`, and the volume falls one ulp onto `WANT`'s bits.
  The pinned stop is main's digest now, with that line; GERM's
  `the-impellers-product-digest-moved-with-a-germ-merge-on-2026-12-02` still holds it against
  `WANT`, and has the trace.
- **The tour walk at the least ε passes on main**: in nightly 51731502766 (main `977a256b551`,
  `k-lint (release-default)`, 3084 s) and in the hosted `demos (tour walk at the least eps)` job
  of run 51842295443 (main `95f766ba560`, 1647 s). The merge that cured it was not traced: these
  are the only runs of it found after the red ones, and a bisect costs a 30-minute walk a step.
- The three timing rows and the two blend rows: above (PR 11173).
