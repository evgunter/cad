---
id: main-red-a-keyed-pipes-cap-is-refused-at-the-least-eps
kind: issue
title: Main red: a_keyed_pipes_cap_walks_alike_at_every_scalar fails at the least eps, 1.37e-12
status: closed
closed: 2026-12-26
pr: 11707
opened: 2026-12-26
priority: P2
cost: E
---

`editor-core`'s
`a_faces_loop_as_a_reader_meets_it::a_keyed_pipes_cap_walks_alike_at_every_scalar`
(`crates/editor-core/tests/a_faces_loop_as_a_reader_meets_it.rs:660`, slow
set) is red on main at `22f6fe66c1` with `CAD_TOLERANCE_EPS=1.37e-12`
(`.config/least-eps`). It passes at 1e-9 and 1e-6 on PR 11400's branch,
which had main merged in. It was run there first and fails the same way:
the fixture is a rectangle and two circles, so nothing that PR changes is in
it.

A node of the document is refused where the test's `body` helper unwraps it
(`:223`):

```
called `Result::unwrap()` on an `Err` value: Failed { node: RecipeNodeId(MintId { ordinal: 48, digest: 9641957628352127643 }) }
```

`Failed` does not carry the node's refusal, and it was not looked at. Nor was
which of the walks fails: the drawn one, a wider scalar's, or one with a
variable moved.

**Done when** the refusal is named, and either the keyed pipe builds at the
least ε or the row says why that ε is out of its reach.

## Closed (GREEN, lane C, PR 11707)

**The refusal**: in the box lane (`over_the_box`, `Sym<Interval>`), node 48, the keyway's cut, refuses
"the Boolean op refused: how the sections' ends pair up where the two solids meet is undecided".
The `topo::GermJoinRead::Nearest` reading encloses ±5.2e-10 against a band of (1.37e-12, 1.37e-11).
**The row has been red at the least ε since FACELOOP PR 11395 added it** (merge `cb9c039cbb9`, run
there locally), so no merge turned it. Pinned red at the least ε on that refusal, held by
`faceloop/a-keyed-pipes-cap-is-refused-over-the-box-at-the-least-eps` (P2). The test's `body` helper
now panics with the node's refusal, as `table` does.
