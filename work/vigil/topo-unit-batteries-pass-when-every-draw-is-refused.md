---
id: topo-unit-batteries-pass-when-every-draw-is-refused
kind: issue
title: Topo's in-crate random batteries for the census pierce and the plane presentations print how much they read and floor none, so one that refuses everything passes
status: open
opened: 2026-12-25
priority: P3
cost: E
---

The same defect as `topo-batteries-count-what-they-read-and-floor-none`,
which lists rows of `crates/topo/tests/`; these are rows inside
`crates/topo/src/`. Found by reading. No tally was measured, so none is
claimed to be vacuous today.

Each battery fails only on a wrong reading, and a refusal is never wrong.
So the reader under test could refuse every draw and the row would stay
green. The tallies that would show it are printed and not asserted.

- `census::pierce_fuzz::a_grazing_edge_is_read_pierced_where_it_pierces`
  (`crates/topo/src/census/pierce_fuzz.rs:372`): `held`, the poses
  refused at `f64`, may equal `read`, and `read` may be zero.
- `a_grazing_edge_across_a_tilted_non_convex_cap_is_read_pierced_where_it_pierces`
  (`crates/topo/src/census/pierce_tilted.rs:186`): the same with `held`
  and `held_iv`. A pose whose prism does not certify is skipped as
  `unbuilt`, so every pose may be.
- `crates/topo/src/injective.rs`, `presentation_rows`:
  - `a_presented_end_holds_the_faces_part_at_random` (`:39290`): `of1`,
    `of2`, `of3`, `vac`, `vac3`, `loc3`;
  - `a_presented_strip_middle_holds_the_faces_part_at_random` (`:39535`):
    `of`, `vac`, `loc`;
  - `a_corner_at_a_vertex_mid_circle_never_certifies_where_it_crosses_the_wall`
    (`:40254`): the claim needs `crossing` above zero, and `certified`
    says whether anything certifies at all;
  - `corners_of_two_conics_are_read_as_their_loops_at_random` (`:65150`):
    `faces`, `presented`.
- `a_run_presents_the_faces_part_of_the_cell_on_random_edges`
  (`crates/topo/src/injective/presentation_rows/shared_run_rows.rs:535`):
  `presented`; a cell not presented is skipped.

Three more skip without counting:

- `a_cell_holding_part_of_a_dented_face_is_never_read_vacuous`
  (`crates/topo/src/injective.rs:38266`) skips every cell whose
  presentation refuses (`let Ok(read) = .. else { continue }`).
- `review_5006_delta::d1_tabs_a_few_bands_wide` and `d2_shallow_edges`
  (`crates/topo/src/census.rs:25882`, `:25939`) take any panic of the
  fixture builder as "fixture refused" (`catch_unwind`), and assert only
  that no collected row says `DISAGREE`. A builder that always panics
  collects none and passes. This is the shape of
  `try-wall-sheet-stands-down-on-any-panic`.

## What a unit here owes

A floor per tally through `test_utils::vacuity::Exposure`, set from a
measured run at each ε row and valid at `CAD_FUZZ_EFFORT=1`. For the
pierce rows, floor the poses that were read and not refused. For the two
`d` rows, count the fixtures built and floor that.
