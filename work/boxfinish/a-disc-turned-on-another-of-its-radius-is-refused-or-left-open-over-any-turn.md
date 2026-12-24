---
id: a-disc-turned-on-another-of-its-radius-is-refused-or-left-open-over-any-turn
kind: issue
title: A disc standing on another of the same radius, turned about their axis, refuses or leaves its boolean open over every box on the turn tried
status: open
opened: 2026-12-24
priority: P2
---


Found while looking for a document in which one arc is centred on another of
its circle (`a-centred-flush-unions-record-parts-on-whether-two-middles-are-one-point`).

**Measured**, `Sym<Interval>`, ε 1e-9, on the branch of that row's PR. Two
discs of radius 1 and height 1 on one axis, the second standing on the first and
turned about the axis by a variable that is boxed alone; the first's rim is two
halves, the second's as below, its seams at `phase`.

| second rim | ±1e-6 | ±1e-3 and ±1e-2 |
|---|---|---|
| halves, 1 rad | the union builds with 26 open, the intersection with 14, the first at `AzimuthCut::Chart` | both refuse on containment, a loop's boundary: `[0, 7.9e-6]`, `[0, 8.1e-4]` |
| halves, a quarter turn | the union refuses, the intersection leaves 4 open | both refuse, `[0, 2.5e-6]`, `[0, 2.5e-4]` |
| quarters, 0.5 rad | both refuse `RegionRayExhausted` | both refuse, `[0, 7.4e-6]`, `[0, 7.5e-4]` |
| quarters, an eighth turn | both refuse on containment, ±1e-6 | both refuse, `[0, 8.7e-6]`, `[0, 8.8e-4]` |

Two of the poses have seams that line up with the other rim's middles or ends at
the nominal, and two (1 rad and 0.5 rad) do not, so lining up is not the cause.

**A lead, inferred.** The margins past ±1e-6 go as the square of the box. So does
the gap of a point of a circle from its own circle, where the point is at a boxed
parameter: `SpanRead::On` reads `[0, 3.3e-6]` at ±1e-3 and `[0, 3.4e-4]` at
±1e-2 on one circle of radius 1, and zero at ±1e-6. That gap is zero at every
member. `work/cpair/two-arcs-of-one-circle-find-their-shared-run-through-each-others-feet`
has a cheaper reading of the same question for two arcs.

**Done** when the 1 rad pose holds the `f64` record over ±1e-3.
