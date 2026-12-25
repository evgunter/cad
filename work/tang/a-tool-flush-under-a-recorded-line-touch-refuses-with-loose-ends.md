---
id: a-tool-flush-under-a-recorded-line-touch-refuses-with-loose-ends
kind: issue
title: A round tool whose top is flush with a plate's, under a rod touching that top along a line, refuses the subtract and the intersection with unpaired loose ends
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by CENSUSREAD's `touch-ends`, reading which operations cut a line
touch. The refusal is the same with that unit's change off.

The plate is `[−1, 1] × [−0.5, 0.5] × [−0.3, 0]`. The rod, `r = 0.25` along
`x` over `[−0.6, 0.6]`, lies on its top and touches it along `y = 0`. Their
union builds, with the touch's face–face record and one edge–face record at
each end. The tool is an upright cylinder, `r = 0.2`, over `z ∈ [−0.5, 0]`,
its top flush with the plate's, so it meets the rod only along the line.

- About `(0, 0.03)`, the line cutting its rim in two points: the union less
  the tool, and the union with the tool in common, refuse
  `Join(BooleanJoin(UnpairedLooseEnds { count: 4 }))`.
- About `(0, 0.2)`, its rim tangent to the line: the same, `count: 2`.

Both results are bodies: the plate with a round hole under the rod, which
the union of a holed plate and the rod builds for the first pose, and the
tool's part of the plate. With a square, a diamond or a corner in place of
the circle the two operations refuse `VertexReadTwice` instead, which TANG's
rows on a vertex read twice hold. `Join` is the class of a broken sew, not of
a pose with no reading, so what the operation reads there should be looked at
before it is given its own refusal.
