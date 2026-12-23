---
id: a-section-edge-takes-the-line-its-planes-determine
kind: unit
title: A section edge takes the line its two planes determine, or its plane and its cylinder, and not the chord of its two ends
status: review
opened: 2026-12-23
priority: P1
cost: M
parent: a-straight-edges-line-is-redrawn-from-its-two-ends-each-time-it-is-described
branch: boxfinish/a-section-edge-takes-its-planes-line
---

**What was there.** A split or a boolean that cuts one plane by another
minted the new edge on the chord between its two ends (`chord_join`'s
`mef_chord` and `mekr_chord`). A chord's direction is worth its ends'
error over its length: over a parameter box the ends' width over it, and
at `f64` their rounding. The two planes determine the direction whatever
the length. In `kitchen_sink#v18` at `± 1e-4` four of the split's section
edges held a direction `1.3e-4` wide and two a slant of `± 1e-4`, all
exact at every member. At `f64` a millimetre edge 500 m out turned by
about `1e-11`.

**The rule.** The chord's one spec (`SegmentCurve`) is offered the line
through its start vertex along `n₁ × n₂` (`geom_brep::planes_segment`), or
along the axis where a plane cuts a cylinder in a ruling
(`geom_brep::ruling_segment`), and takes it where it holds the edge
(`geom_brep::edge_line`). Otherwise it is the chord.

**The sine between the normals is asked first** (`chord_planes_sine`), and
at a hundredth or under the edge is the chord. The direction is divided by
that sine, and at a box of no width its enclosure passes what `edge_line`
allows from about 3e-4 down, where no narrower box answers.

**The certificate reads a line's height over a plane in two parts** where
its one identity stalls (`geom_brep`'s within-band reader): the height at
the start, and the rise over the span. Along `n₁ × n₂` the two together
pass the symbolic tier's coefficient cap where neither does alone.
