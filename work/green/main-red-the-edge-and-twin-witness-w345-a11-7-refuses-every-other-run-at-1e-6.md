---
id: main-red-the-edge-and-twin-witness-w345-a11-7-refuses-every-other-run-at-1e-6
kind: issue
title: Main red at 1e-6: the edge and twin witness w345 e1 a11.7 d-1e-7 builds 3 of 6 runs, 5 wanted
status: open
opened: 2026-12-23
priority: P1
cost: E
---

`sweep::all near_tangent_pierce_poses::the_edge_and_twin_witnesses_build`
(`crates/sweep/tests/near_tangent_pierce_poses.rs`, fast set) fails at
ε 1e-6 on main `629fa930b87`, run alone in a cloud container. It passes
at 1e-12, and the default ε skips it. It reds `test (kernel)` on every PR
that runs `sweep` at 1e-6.

Found on PR 9830's gate (run 51359634759); the PR's own arm switched off
leaves it red, and so does main without the PR.

The pose `d = -1e-7` pins five of its six runs built and builds three:
`prism ∪ cube`, `prism ∩ cube` and `prism ∖ cube` refuse
`Escalated(Crossing(OnEdge))`, `bool_contact_vertex` at 9.6256e-6 against
an escalation of 1e-5. Its twin `d = 1e-7` refuses its three `cube, prism`
runs, as pinned. Not bisected.
