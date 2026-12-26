---
id: a-ray-nearly-along-a-line-edge-is-read-as-meeting-it-on-a-lower-bound
kind: issue
title: a ray nearly along a line edge is read as meeting it on a lower bound alone
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
pr: 10731
branch: attempts/line-edge-met
---


## The finding

`point_in_solid` answered `In` for a point a metre and a half outside an
L-shaped prism, at `f64`, at the default ε (PR 10525's review found it at the
least one). The union of the prism and a block out there lost the block, and
so did the block less the prism.

A ray's distance from a line edge is enclosed by its rounding over the sine
of the two lines' angle (`census::ee_lines_closest`), so beside an edge it
runs nearly along the enclosure is wide. `solid_contain::edge_meets` decided
its lower end alone, and read "not past the band" as the edge met. The edge
then counted half a crossing for each of its faces, for a ray that crossed
neither.

PR 10643 is the same defect of a curved edge.

Points inside read `Out` too: 3 of 154,701 on a bar 50 m long (PR 10731's
review).

## The rule

A lower bound shows an edge passed, and an upper one shows it met. Both are
read by one function, for line and curved edges alike
(`solid_contain::edge_gap`, `Reach::between`). Between the two the ray is set
aside, never as final.
