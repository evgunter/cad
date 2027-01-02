---
id: a-row-that-counts-the-lanes-work-reds-when-other-rows-share-its-process
kind: issue
title: A row that counts the rotational lane's work goes red where other rows share its process
status: open
opened: 2026-12-26
priority: P4
cost: E
---

`props::quad::rotational::swap_rows::sphere::a_face_entered_for_its_side_reads_its_volume_wherever_it_is_placed`
asserts that a run entered no edge (`work.entered == 0`), read off
`lane_work_by` (`crates/geom-brep/src/props/quad/rotational.rs`). Its counters,
`ASSEMBLED` and `ENTERED`, are process-wide, as their docs say: a reading is one
test's only where the test has its process to itself, as under nextest. Any
other row that enters an edge meanwhile moves the count.

`cargo test`, and so `local-scripts/test-fast.sh`, runs a binary's tests in one
process. Measured on 2026-12-26 at ε 1e-6, the module `swap_rows::sphere` alone:

| `--test-threads` | Runs | Red |
|---|---|---|
| 2, main at `3edd13a741` | 20 | 8 |
| 2, `ssi/edge-reads-its-row`, which changes nothing there | 20 | 9 |
| 1, the same branch | 1 | 0 |

CI's gate runs nextest and never sees it. The rows of `crates/sweep/tests` that
read the same counters (`a_face_entered_for_its_side_measures_as_the_body_alone`,
`a_face_the_lane_sides_is_assembled_once`) were not run this way.

**Wanted:** a count that belongs to the reader (a thread's own, where the run
stays on its thread), or a message on the row that says to run it under nextest,
as `sphere_twin_rows_interval.rs` does.
