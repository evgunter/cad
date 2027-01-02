---
id: a-gap-between-two-flanks-is-no-number
kind: issue
title: gap refuses two flanks, though their sections say how far apart they are
status: open
opened: 2027-01-02
priority: P2
cost: M
---

`gap` between two screws' flanks refuses: "a gap cannot be measured between a
free-form face and a free-form face. Recourse: pick another pair, or require a
clearance between two faces" (main at `5f803b0296d`, each of an M6 thread's four
walls against a wider one's; the cells are `gap` in
`crates/editor-core/src/eval/measure.rs`).

On one axis, at one pitch and hand, their flat sections say how far apart they
are. The walls stand nearer than the sections do by a factor that changes with
the distance from the axis, so the number is an enclosure and no closed form of
the two curves. What a measure answers where its value has a width is the
question to settle first.
