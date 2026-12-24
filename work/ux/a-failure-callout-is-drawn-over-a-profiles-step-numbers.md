---
id: a-failure-callout-is-drawn-over-a-profiles-step-numbers
kind: issue
title: a failure callout is drawn over the step numbers of the selected profile
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

Left over from `a-failure-callout-is-drawn-over-the-axes-and-the-scale-bar`,
which had this by reading. Driven since: `crates/pncad/tests/plate_param.pncad`
in a 1280×700 window (`examples/drive.rs`), a fillet of 10 m on the block's
front edge, then the block's `Profile` selected. The callout stands over the
front of the block, across the top of the number `loop 0: 0, 4` and over the
numbers behind it. The panel's rows are read against those numbers.

`place_callouts` (`crates/viewer/src/pane/viewport.rs`) keeps clear of what
is fixed to the viewport. The numbers are not: they stand on the profile, so a
callout that kept clear of them would move for them as the camera turns, and
would come and go with the selection.

## Fix

Not decided. Either the callouts give way to the numbers while a profile is
selected, or a number that a callout would cover is placed clear of it.
