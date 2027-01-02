---
id: a-range-over-a-boolean-overflows-the-smallest-stack-test-at-opt-0
kind: issue
title: a_range_over_a_boolean_leaves_room_on_the_smallest_stack overflows its 640 KiB on a dev build of main
status: closed
priority: P2
cost: E
opened: 2026-12-24
closed: 2027-01-02
---

## Finding

`range_over_a_boolean_stack::a_range_over_a_boolean_leaves_room_on_the_smallest_stack`
(`crates/editor-core/tests/range_over_a_boolean_stack.rs`) aborts with a
stack overflow. Measured on a cloud session's box, dev profile, default ε,
on main `ce89b235a3` (with `merge_faces.rs` and `emit_topo.rs` as main has
them), twice of two runs, in 0.13 s. It is in the slow set, so no PR gate
runs it unless the diff edits its file. It guards the page's one mebibyte
in the browser, where an overflow ends the page with its unsaved work.

Not looked at: whether the nightly's build overflows too, and since which
commit.

## Closed (GREEN, lane C, round 19)

On main `origin/main` of 2027-01-02, the row passes on the build that CI's slow
set uses (libraries at opt-level 1, the test binary at 0 through
`scripts/rustc-test-crates-opt0.sh`), and overflows only where the libraries
are at opt-level 0 too, as in a plain `cargo test`. There the range took more
than 1.5 MiB and at most 2 MiB (read on stacks of 1, 1.5, 2, 3 and 4 MiB). The
row's budget, five eighths of the page's one mebibyte, was measured at opt-level
1 and guards the page, which is never built at 0.

So the row now states its budget for the levels the product ships at:
`test_utils::own_thread::LIBRARY_OPT_LEVEL` (from a build script that reads
cargo's `OPT_LEVEL`) names the level the library code is built at, and at "0"
the row runs the range on four times its room, where it still holds that the
replay reaches the boolean and proves it. It passes on a plain dev build.
