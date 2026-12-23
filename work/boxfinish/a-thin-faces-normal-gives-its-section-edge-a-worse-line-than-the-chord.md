---
id: a-thin-faces-normal-gives-its-section-edge-a-worse-line-than-the-chord
kind: issue
title: On a face micrometres wide the planes' line of a section edge is worse than its chord, and a split that chords certify refuses at a box of no width
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
refs: [a-section-edge-takes-the-line-its-planes-determine]
---

`geom_brep::planes_segment` gives a section edge the line along
`n₁ × n₂` where the sine between the normals conditions it. The sine says
how the two normals' errors carry into the direction, and nothing says how
large those errors are. A face's normal is worth its corners' error over
the face's *width*. Where the face is far narrower than the edge is long,
the planes' line is the worse of the two, and the chord does not depend on
that width.

**Measured** at `Sym<Interval>`, against the same splits with a section edge
drawn as its ends' chord, on random boxes with sides from 3e-8 to 100 m,
some with corners
jittered up to the band. In two runs of 73 and 74 splits, four distinct
ones that chords certify are lost (8 and 9 are gained). Their bodies are
0.19, 0.31, 0.53 and 2.0 µm thick, the last three 30 to 300 m out. Two were
traced, both on parameter boxes a few 1e-14 m wide:

| thickness | edge | distance out | what is undecided |
|---|---|---|---|
| 0.19 µm | 1.9 m | 0 | `edge_line_holds`, the line up to 1.8e-8 off |
| 2.0 µm | 2.1 m | 30 m | `carrier_endpoint_end`, up to 3.1e-8 |

At `f64` all of them build. On 2,812 walls cut square at a box of no width,
edges 1e3 to 1e5 times the thickness out to 30 m, and 1e6 times it at the
origin, none was lost.

**The question** is what a decision on it would read. The two enclosures'
widths are no answer, since a pick by them would be the box's
(`edge_line`'s docs). A record of how well a stored plane's normal is known
would be one, and no plane has it. A decision on the face's width against
the edge's length is another, and reads the shape rather than the error.

