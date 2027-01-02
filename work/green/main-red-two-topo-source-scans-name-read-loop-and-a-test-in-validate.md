---
id: main-red-two-topo-source-scans-name-read-loop-and-a-test-in-validate
kind: issue
title: Main red (slow set): topo's edge-view scan names live.rs's read_loop, and the numeric-target scan names a test in validate.rs
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by BOXFINISH on 2026-12-24, in a hosted slow run of `topo` at
`a18d4acde2` (main `9c11a369e6` in it), whose own change touches neither
file. Both sources read the same on main at `5ff96f7bb73`. Both scans are
in the slow set, so no PR's gate runs them.

- **`live::tests::production_reads_an_edges_curve_only_through_the_view`**
  names `read_loop` in `crates/topo/src/live.rs`, which looks a curve up
  with `body.curves.get(curve)` (commit `2ec89ecf602`, the point loops).
  A curve that does not resolve is there taken for one with an extent, and
  the loop is handed on for its reader to report. The scan's list `RAW` is
  for readers that report their own miss, so either the reading goes
  through the edge's view, or the list's rule and `read_loop`'s entry say
  why this one hands the miss on.
- **`shell_tolerance_chain::no_production_file_reaches_the_numeric_target_routines`**
  names `crates/topo/src/validate.rs`, where only a test
  (`a_face_fitted_at_a_larger_factor_is_certified_with_none`, commit
  `99821d4ffeb`) calls `certify_offset_over_at`. No production code does.
  The scan strips comments and strings (`test_utils::source::code_only`)
  and not test-only modules, where the edge-view scan leaves them out
  (`policy_lane::origin_census::production`). The cure is in the scan.

**What done is.** Both pass, and a mutant of each (a raw read in another
production function; a production call of one of the routines) still turns
it red.

2027-01-02, main `00023a7daf5`: the edge-view scan names a second reader, `crates/sweep/src/blend/cut_parts.rs:114` (`shape`, by `get_curve_geom(`).
