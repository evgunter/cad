---
id: a-curved-keels-reversed-side-refuses-self-contact-unread-at-the-splits-finish
kind: issue
title: A curved keel's side grafted reversed refuses SelfContactUnread on two edges along one curve at the split's finish, before its wedges reach the gate
status: open
opened: 2026-12-17
priority: P2
cost: E
---

## Finding

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`) reds
`sweep::all a_curved_keel_in_the_plane::the_keels_side_grafted_reversed_refuses_its_wedges_at_the_gate`
(`crates/sweep/tests/a_curved_keel_in_the_plane.rs:172`). The V turned −20°,
with its side grafted reversed, refuses at the split's finish:
`Finish(ResultNotAtRest { side: Above, … SelfContactUnread { solid: 1v1, cells: [Edge(29v3), Edge(31v3)], kind: EdgeCurve } })`.
The row expects the refusal at its wedges.

No open row names this test.
`work/embedgate/the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid.md`
holds the same refusal kind (`EdgeCurve`) on other bodies.

The refusal kinds involved (`EmbeddingUncertified`, `SelfContactUnread`, `BoundaryMeetsItself`) exist only on the gate: none appears in `crates/` on main `2bc8597ba0`, the gate's last main merge. So the gate's at-rest gate brought it. Which gate merge first turned it red has not been traced.

## Fix

Read whether the two edges along one curve are the keel's recorded
contact. If they are, this is that row's tie and the test attaches there.
If not, re-pin the test at the refusal it now reaches.

## Answer (2026-12-23, `embedgate/arcs-tied-end-to-end`)

The two edges are the keel's recorded lips, two arcs end to end on one
circle. That is
`the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid`,
and with it built the split finishes and the row reaches the refusal at its
wedges that it expects.
