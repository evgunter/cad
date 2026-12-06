---
id: main-red-the-steep-cut-cones-turned-interval-leg-builds-at-1e-12-against-its-unbuilt-pin
kind: issue
title: Main red at ε = 1e-12: a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone pins its turned Interval leg unbuilt, and it builds
status: open
opened: 2026-12-06
priority: P1
cost: C
---


## Finding

From EMBED's lane `embed/one-unread-corner` (PR 8404, 2026-12-06),
attributing the sweep file's reds at ε 1e-12 for its review.

`self_intersection_proves_injectivity::a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) holds its
`Interval` legs finer than 1e-11 to what they read at 1e-12 (`Fine`):
"as built and far out refused `Departure`, turned and mirrored not
built". At ε 1e-12 it panics at line 10693:

```
((1.0, 0.0, 1.0), (0.75, 0.7, 4.24), false), Turned at Interval is pinned unbuilt and builds: pin what it reads
```

The same message on main `b203ee3391` (the PR's merge base) and on the
PR's head `43f7e68d38`, run alone at ε 1e-12; PR 8404 changes nothing
the row reads (its counters: 0 posed answers changed over 31,348 asks).
No row on any slate named this test.

## What is needed

Read what the turned `Interval` leg now reads at 1e-12 and pin that
(the message asks for it), after finding which merge made it build:
`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`
is the nearest open row (the base cut's own build at 1e-12), and may
share the cause.
