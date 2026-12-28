---
id: an-offset-no-member-meets-pins-nothing-under-the-first-refusal-mutant
kind: issue
title: an_offset_no_member_meets_leaves_no_run_open passes under the first-refusal mutant, so nothing pins run_left_open's ladder
status: open
opened: 2026-12-28
priority: P4
cost: E
---


Found by VIGIL's daily check of 2026-12-27, in four runs of
`scripts/any-first-mutant.sh` at main 143a3f8b82d (hosted run 52219177886 and one
box, the old script and PR 11979's alike). The nightly's own job lost its runner
on 12-26 and 12-27, so no nightly has said this yet.

`run_left_open` (`crates/geom-brep/src/curve_pair/pose.rs`, since PR 10826) asks
two readings under `Answering::Any`, and names
`curve_pair::lines_beside_rows::an_offset_no_member_meets_leaves_no_run_open` as
its pin. With that ladder refusing at its first kept reading, the test still
passes: the first reading (`along`) answers in its poses, or the second is never
needed. Which was not looked into.

**Done when** the site has a pin that goes red under the mutant, or its marker
says why none can.
