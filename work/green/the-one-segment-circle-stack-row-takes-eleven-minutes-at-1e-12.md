---
id: the-one-segment-circle-stack-row-takes-eleven-minutes-at-1e-12
kind: issue
title: every_one_segment_circle_stack_builds_at_every_degree takes 660 s at 1e-12 in release, against 70 s at 1e-9
status: open
opened: 2026-12-24
priority: P4
cost: M
---


Found by PR 10227 and timed by its review (2026-12-23).

## Finding

`one_segment_loop::every_one_segment_circle_stack_builds_at_every_degree`
(`crates/sweep/tests/one_segment_loop.rs`, in the slow set), run alone in
the release profile on a 4-core session box, passes at both ε:

| ε | main at `7e98e359c2` | PR 10227 at `d54fdb2ff6` |
|---|---|---|
| 1e-9 | 70.7 s | 69.9 s |
| 1e-12 | 660.7 s | 659.4 s |

In the profile `cargo nextest run` takes by default it had not finished at
1e-12 after 34 minutes on the same kind of box.

Not traced. The row builds 25 lofts and measures each one's volume, and its
doc says that the quadrature need not reach its target at every ε, so the
volume is the place to look first. Its time on the hosted nightly was not
read. `the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally`
is the same shape on another test.

**Done when** the time is explained, and either it comes down or the row
measures fewer of the 25 at 1e-12.
