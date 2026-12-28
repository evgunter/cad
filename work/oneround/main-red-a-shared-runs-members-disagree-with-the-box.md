---
id: main-red-a-shared-runs-members-disagree-with-the-box
kind: issue
title: main-red: a shared run's row finds one member whose verdict the box denies
status: dispatched
opened: 2026-12-26
priority: P1
cost: C
branch: oneround/shared-run-members
---


`census::ladder_question_rows::two_boundaries_that_share_a_run_record_what_every_member_records`
(`crates/topo/src/census/ladder_question_rows.rs:233`, slow set) fails at its
final assertion, `holds_beside("shared_edge_run", 600)`, with one case `parted`,
one `beside` and one `wrong`, where all three should be 0. The draw is seeded, so
the failure is the same each time.

- **Seen** in the slow-set jobs of PR 11746 (run 52022849756, on main
  `3d0747f69d2`) and PR 11734 (run 52028354975, on main `9822de372da`).
- **Not theirs.** Both PRs' runs before it passed the row (52020492347 and
  52020420382, on main about `44413e61c1b`), and neither changed Rust of its own
  in between, only what it merged from main.
- **PR 11713 broke it** ("A stored direction is a unit vector, and a rigid motion
  changes no parameter"). Run 52034250748 ran this one row at three commits: it
  passes at `144e0bd7a6c`, that merge's first parent, and fails at `57c015e2e1b`,
  the merge itself, and at `32dbd64e480`, a later one. The row builds its lines
  and circles from such directions.
- **It may have uncovered the case and not made it.** The box answers more of the
  same 600 draws since: 1,042 of the row's questions before, 1,278 after. So the
  box may have refused this one before. That was not read.

In the `wrong` case the box answers that the two boundaries share a run, and a
member of the box answers that they do not:

```
[[Straight([[(0, -3e-8, -1), (0, 3e-10, 1)], [(0.5, -0.001, -1), (0, -0.001, -1)]])],
 [Straight([[(-0.5, 0, -1), (0, -0, 1)], [(0, 3e-10, 1), (0, -0, 1)]])]] ±9e-11
at -9e-11: false (RunShared, Negative) / the box: Some(true) (RunShared, Positive)
```

**Production reaches the question over a box, so this is P1.** `flush_at_rest`
(`census.rs`) asks `shared_edge_run` of two aligned faces on one carrier, and the
document's product check calls it at every scalar
(`crates/editor-core/src/product.rs:2099`). A wrong *yes* takes the pair on to
the area readings, and a wrong *no* drops it. No document that reaches the case
is known.
