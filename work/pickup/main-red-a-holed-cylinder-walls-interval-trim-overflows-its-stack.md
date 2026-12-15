---
id: main-red-a-holed-cylinder-walls-interval-trim-overflows-its-stack
kind: issue
title: Main red (slow set): trim_3_windows_interval's holed cylinder wall row overflows its stack
status: open
opened: 2026-12-15
priority: P1
cost: E
---

Found by a reviewer of PR 9310 and relayed by the SPLICE orchestrator, 2026-12-14. Filed by SPLICE lane H. No open row held it.

`crates/editor-core/tests/trim_3_windows_interval.rs`'s `a_holed_cylinder_wall_drops_the_cells_in_its_hole` overflows its stack on main. Its process dies on the overflow, not on an assertion, so it reports nothing about the trim it pins.

Not reproduced by the filing lane. Wanted:
- reproduce on main;
- find whether the overflow is unbounded recursion (a kernel defect) or a deep but finite walk that a larger test thread stack would hold;
- then fix or re-scope.

## Closed

**A deep but finite walk, and not deep at all: large frames.** Reproduced on main `26bc7ffb03` in a debug build, where it overflows after 2.3 s. It passes with `RUST_MIN_STACK` at 4, 8, 16, 32 and 64 MiB and at 1 GiB, in 9.4 s each. A hosted probe (`probe.yml`, opt 1, no opt-0 wrapper) passes it on the default 2 MiB. Under gdb the overflowing stack is 78 frames with no recursion, 2.09 MB in all. Three opt-0 frames carry most of it:
- `topo`'s `Body::split_edge_landing` at `Sym<Interval>`: 538 KB
- `topo::pcurves::split_cache`: 354 KB
- `geom_brep::pcurve_cache::derive_class_zero`: 291 KB

At opt 0 every temporary of their large values keeps its own slot: `MintedEdge<Interval>` is 21 KB, `EdgeCurve<Interval>` 5 KB, and the carried-rows pair 15 KB (`-Zprint-type-sizes`).

**Fix (PR body).** The PR test job builds integration binaries at opt 0 for build time (`scripts/rustc-test-crates-opt0.sh`). Every place that sets that wrapper now also gives the test threads `RUST_MIN_STACK=8388608`. The wrapper's doc says why (THE STACK), and so does the row. A row that pins a door's depth names its own stack (`on_the_smallest_stack`), which this does not change.

**Same cause, closed with it:** GREEN's `main-red-the-dual-interval-corpus-row-overflows-the-stack-again` (moved here). Locally at opt 0, `m10_di_dual_corpus::dual_interval_evaluates_with_the_interval_value_channel`, `dual_slots_counts::five_parameters_refuse_at_four_slots_and_bind_at_eight` and `dual_slots_counts::slot_i_of_an_eight_slot_build_is_its_one_slot_build_past_the_fourth_slot` overflow on the default stack and pass at 4 MiB and 8 MiB. `dual_slots_counts::a_prior_under_another_seeding_order_or_length_serves_only_like_slots` overflows on the default stack too; its 8 MiB reading is in the PR's slow set.
