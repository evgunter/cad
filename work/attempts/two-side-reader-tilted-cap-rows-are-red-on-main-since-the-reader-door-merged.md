---
id: two-side-reader-tilted-cap-rows-are-red-on-main-since-the-reader-door-merged
kind: issue
title: Two side-reader tilted-cap rows the reader door added are red on main: one reads a point Out where it pins an unanswered reading
status: open
opened: 2026-12-20
priority: P0
cost: M
---


## Finding (2026-12-20, filed by the EMBED orchestrator)

Two rows in `crates/topo/src/side_reader_tilted_cap_rows.rs` fail on main at `90e3bf07e6`, in the gate's `test` env (`topo --lib`):
- `side_reader::boxed_brick_rows::tilted_cap_rows::an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many` panics at :356: "no ray and no volume reads at ±0.45, (-0.45, 0.6): Ok(Ok(Out))".
- `side_reader::boxed_brick_rows::tilted_cap_rows::review_a_box_answering_on_another_aim_holds_its_witness_record` panics at :491: "boxes that answer on another aim than their witness: 0".

**How it was found.** The hosted gate on PR 9629 (EMBED share-nothing) went red on them (run 50587660135, job `test (kernel)`, head `0ef0338188`). The EMBED lane then reproduced both failures with that PR's one topo hunk (`crates/topo/src/cover.rs`) reverted to main's. So topo's source is main's, and the rows are red on main itself.

**Where they came from.** The rows reached main with the reader door (PR 8457, merged `c038b6a58b` at 2026-12-20 05:18Z), through `c27604f375` and the review commits `a3d01b1092`, `4aa9e0dd05` and `f240e9f42f`. The gate on 8457's head `10cf9339d2` reads `cancelled`, not success. The only topo change merged after 8457 is two lines in `census.rs` and `props.rs`, from `restfront/planar-loop-simple` (PR 9602, whose head did not contain 8457). Which side of that pair turns the reading `Out` was not traced.

**Not known:**
- whether `Out` is a correct reading the rows did not expect, or a wrong one;
- which change turns it.

**Band.** P0: it is red on main, so every PR that runs topo's fast set is red until it clears.
