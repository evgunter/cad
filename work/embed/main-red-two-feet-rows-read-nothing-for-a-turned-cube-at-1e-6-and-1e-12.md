---
id: main-red-two-feet-rows-read-nothing-for-a-turned-cube-at-1e-6-and-1e-12
kind: issue
title: Two feet rows are red at ε 1e-6 and 1e-12: a part beside the turned cube's face is read by neither its feet nor its whole
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found on `embed/head-on-any-carrier` at `3c28e30856` (PR 9999 with PR 10051
in it), before either has landed. The per-PR gate runs these rows at the
default ε alone and the nightly at all three, so they turn main red the night
after they land.

`clearance::part_distance::feet_rows`
(`crates/topo/src/clearance/part_distance/feet_rows.rs`), green at `1e-9`:

| row | 1e-6 | 1e-12 |
|---|---|---|
| `a_part_over_a_slot_clears_and_one_over_a_tongue_refuses` (`feet_rows.rs:499`) | red | red |
| `a_part_that_comes_down_over_the_face_is_not_cleared_by_where_it_began` (`feet_rows.rs:399`) | red | green |

Each part named is one read *turned*, "None by its feet, None whole", where
the row wants `Clear` at 1.03 or 2 bands, or `InBand` at half of one. So the
reading answers nothing: no wrong verdict. Not traced: whether the margins the
row leaves are too thin for the turned coordinates' rounding at those ε, or the
reading gives up.

**Done when** both rows hold at the three ε.
