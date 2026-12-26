---
id: main-red-a-keyed-pipes-cap-is-refused-at-the-least-eps
kind: issue
title: Main red: a_keyed_pipes_cap_walks_alike_at_every_scalar fails at the least eps, 1.37e-12
status: open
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
