---
id: main-red-the-gather-under-a-union-certifies-in-two-leaves-where-its-row-pins-four
kind: issue
title: main red: the gather under a union certifies in two leaves with the read door shut, where its row pins four
status: closed
opened: 2026-12-27
priority: P2
cost: C
closed: 2026-12-27
branch: boxfinish/two-leaves-with-the-door-shut
pr: 11801
---

`a_gather_records_its_gate_once_at_every_taker::the_gather_under_a_union_driven_certifies_its_leaves`
(`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs`, slow set, eps 1e-9)
fails at the pose with the read door shut over ±0.1 rad: every leaf certifies and none is refused, in
2 leaves where the row pins 4.

- **Seen** on main alone at `d5627c47558` (2026-12-26), and with the same message on the branch of
  PR 11705 with that main merged.
- **Green** on the same branch at `ba29368c8dc`, earlier the same day, before that main.
- So a merge to main on 2026-12-26 moved it. Not bisected.

The row's doc says that 2 leaves at ±0.1 is what a drive gives "where a moving value's ends are its
own number's", so the count is one the row was written to catch, and not only a better one.

**Done** when the cause is known, the 2 leaves are found sound or not, and the row pins what is right.

## Closed: two leaves are right, and the row pins them

PR 11713 moved it (merge `57c015e2e1b`; its first parent passes). A direction made over a box is now
each component's own range there (`Real::unit_along` at `Interval`), where the plain quotient counted
the length's width twice.

Over the half box from -0.1 to 0 rad, 8 pairs of the turned block's edges, each pair meeting at a
corner, were undecided at `CensusRead::EdgesParallel`: 0 was in the sine's enclosure (0 to 2.66 at the
narrowest). It is now 0.629 or more, so the two are not parallel and the leaf is not split.

**Right at the members read:** at 40 angles across that leaf the 8 pairs' sine is 1 to rounding, and
stands in the enclosure before and after. Each half leaf's record is the witness's, and so is that of
each of the row's nine members over ±0.3 rad.

**What the row still catches:** with a moving value's ends its own number's, the shipped drive takes 2
leaves at ±0.1 and 8 at ±0.3, where it takes 1 and 4. With a span's length read between its placed
ends, the drive with the door shut takes 4 and 16, where it takes 2 and 8.
