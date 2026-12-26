---
id: a-range-over-a-boolean-overflows-the-smallest-stack-test-at-opt-0
kind: issue
title: a_range_over_a_boolean_leaves_room_on_the_smallest_stack overflows its 640 KiB on a dev build of main
status: open
priority: P2
cost: E
opened: 2026-12-24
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
