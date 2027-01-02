---
id: topo-batteries-count-what-they-read-and-floor-none
kind: issue
title: Topo batteries count what they read, or skip what they cannot, and set no floor, so a battery that exercised nothing passes
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

Each battery below keeps a tally of what it exercised, prints it, and
asserts nothing over it. A passing row's print reaches nobody on the gate
(`test_utils::vacuity`'s module docs), so a run that exercised nothing is
the same green. Found by reading; no tally was measured.

- `review_cleave_farplane::fuzz` (`crates/topo/tests/review_cleave_farplane.rs:347`),
  under `fuzz_axis_aligned_f64`, `fuzz_rotated_f64` and `fuzz_interval`:
  the one assertion is that `wrong` is empty. `point_in_solid` answering
  `Err` for every probe leaves `wrong` empty; `decided`, `far` and
  `refused_far` (a refusal more than `2Kε` off the boundary) are printed.
- `review_cleave_farplane::corner_fuzz` (same file, `:485`), under
  `corner_fuzz_f64_and_interval`: the same, with `decided`.
- `census_g2_carrier::near_parallel_pairs_never_contradict_and_agree_on_their_margins`
  (`crates/topo/tests/census_g2_carrier.rs:555`): its second half, that
  the two orders' escalated margins agree, runs only where both orders
  escalate on one predicate. `compared` counts those cells and is
  printed. This half is probably vacuous today: the row asks with
  `CarrierPremise::Decided`, every plate overlaps the slab in area, and
  the row below it
  (`the_band_edge_is_where_the_lemma_stops_and_the_margins_still_agree`)
  says it asks with `InBand` because under a decided premise a certified
  interior point answers an in-band walk `PositiveArea` in both orders,
  "no measurement of where the walk's frames part". Not measured: print
  `compared` at each ε row first.

A smaller one of the same kind:
`review_m3_pr6::r4_extended_sweep_volume_identities`
(`crates/topo/tests/review_m3_pr6.rs:504`) says "the sweep must EXERCISE
both outcomes to mean anything" and floors `closed` at one of forty
cells; `refused` is only printed.

Two in `crates/topo/tests/union_flush_onto_edge_contact.rs`, where the
rows assert plenty else and one named claim is unfloored:

- `assert_classes` (`:96`) is the only reader there of
  `naming.edge_classes`, and skips a row whose vertex the operand does
  not hold (`continue`, twice). It returns nothing, so an op that writes
  no class row, or only rows it skips, passes the check whose doc says
  "red where a pair's rows are kept apart". It should return the count it
  read, and each caller whose op meets a vertex pair should floor it.
- `joined_folds_certify_and_build_one_body_in_every_order` (`:270`) says
  the six orders' bodies have one vertex, edge and face count, "for each
  span (16, 24 and 12)", and asserts only that the six agree. The counts
  belong in the assertion.

`classes_hold` (`crates/topo/tests/a_vertex_read_by_two_sector_passes.rs:302`)
is `assert_classes` over again: the same two skips, and no count.

And one in `crates/topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs`:
`a_fate_edge_touching_a_corner_of_its_faces_division_builds` (`:1751`)
says 9 of its 18 cells reach the arm it is named for, and nothing reads
whether any does: `builds_against` is handed no corners, so its count is
always zero. Its sibling
`a_fate_corner_inside_an_edge_of_its_faces_division_builds` asserts
`read > 0` on exactly the cells its doc names, which is the shape to copy.

The mutator sweeps of `crates/topo/tests/review_m1_pr5.rs` keep no tally
at all. `assert_tier1_after_all_public_mutations` (`:623`), under four
rows, and the loops of `exhaustive_mutator_sweep_empty_outer_family`
(`:842`) check tier 1 only where `ring_move`, `kfmrh` or `mfkrh_plug`
answered `Ok`. An operator that refused every pair would leave all five
rows green. The sweep should return how many of each it accepted.

## What a unit here owes

A floor per tally, through `test_utils::vacuity::Exposure`, set from a
measured run at each ε row and with the margin a varying seed needs (the
two fuzzes open with `fuzz::start`). `refused_far` is the stronger claim
if it measures zero: a probe past `2Kε` that refuses is a reach loss. For
the near-parallel row, if `compared` measures zero, ask with `InBand` as
its neighbour does, or drop the margin half and its derivation and let
the neighbour own it.
