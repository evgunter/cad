---
id: topo-batteries-count-what-they-read-and-floor-none
kind: issue
title: Three topo batteries count what they read, print it and set no floor, so a kernel that refuses everything passes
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

## What a unit here owes

A floor per tally, through `test_utils::vacuity::Exposure`, set from a
measured run at each ε row and with the margin a varying seed needs (the
two fuzzes open with `fuzz::start`). `refused_far` is the stronger claim
if it measures zero: a probe past `2Kε` that refuses is a reach loss. For
the near-parallel row, if `compared` measures zero, ask with `InBand` as
its neighbour does, or drop the margin half and its derivation and let
the neighbour own it.
