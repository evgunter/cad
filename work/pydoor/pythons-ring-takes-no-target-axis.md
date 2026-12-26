---
id: pythons-ring-takes-no-target-axis
kind: issue
title: Doc.bolt_circle and circular_pattern take an axis read off a body or a mated pair, and not the target space's own axis
status: open
opened: 2026-12-26
priority: P3
cost: E
---


`pncad::pattern::RingAxis` (`crates/pncad/src/pattern.rs`) has three
arms: `Mated`, `About` (an axis read off a body in the target space) and
`Target(TargetAxis)`, the target space's own axis. Python's `RingAxisArg`
(`crates/pncad-py/src/py/doc.rs`) has the first two. So a ring about the
`z` that both of its parts are drawn about, one word in Rust, needs an
axis read off some body in Python. A row takes `"x"`, `"y"` or `"z"` as
its direction already (`Doc.linear_pattern`), and a ring's `axis` could
take the same words.

Met at `TestImpeller` (`crates/pncad-py/tests/test_north_star.py`), which
reads the axis of the hub's wall where the tour's
`demos/tour/src/impeller.rs` writes `RingAxis::Target(TargetAxis::Z)`.
That works because the impeller's hub is round. The gap bites where no
body in the space has the axis.
