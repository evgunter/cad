---
id: a-path-sweep-whose-legs-meet-finishes-unrefused
kind: issue
title: A path sweep whose distant legs cross finishes: the at-rest finish's census does not read one solid's walls crossing each other
status: open
opened: 2026-12-05
priority: P1
cost: M
---


## Finding

The unit `a-planar-chain-sweeps-as-one-body-of-extrude-and-revolve-walls`
requires a chain whose distant legs collide to refuse at the at-rest
finish, and never silently. At f64 it does not. The row
`a_chain_whose_legs_meet_refuses_at_its_finish`
(`crates/sweep/tests/a_profile_swept_along_a_chain_is_one_body.rs`) sweeps
the unit square `x ∈ [−0.5, 0.5]` along three legs:
- `line 4`;
- a turn of `1.5π` about the line `x = 1`;
- `line 2`.

The last leg runs from `(x, z) = (1, 3)` to `(−1, 3)`, through the first
leg's slab (`x ∈ [−0.5, 0.5]`, `z ∈ [0, 4]`). On CI (PR 8475, run
47618107475, job "test (kernel)") `path_sweep::<f64>` returned `Ok` with
a 10-face body. The finish it passes through is `T::leaf`, i.e. tier 3
plus the census (`crates/sweep/src/path_sweep.rs`, the
`close_already_checked` and leaf step at the end of `path_sweep`).

The census's own account (`crates/topo/src/census.rs:150-172`) says a
shell crossing itself blocks as a pierce or an edge cross of the solid,
or as `BoundaryCrossesItself`. This body's last-leg plane walls cross
the first leg's plane walls along segments, and none of those fired.
Either that reading does not run on a single solid freshly finished by a
sweep, or it misses plane-wall crossings of this shape. Which of the two
it is, is this row's first question.

The row is pinned red at what main produces (`Ok`) and cites this row.
It goes red the day the finish refuses.

Signed (PYDOOR chain-sweep lane, PR 8475).
