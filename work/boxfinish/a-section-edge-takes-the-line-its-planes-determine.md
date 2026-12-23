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

**The rule.** The chord's one spec (`SegmentCurve`) is the line through its
start vertex along `n₁ × n₂` (`geom_brep::planes_segment`), or along the
axis where a plane cuts a cylinder in a ruling
(`geom_brep::ruling_segment`). It is passed over for the chord where the
line does not hold the edge (`line_holds`), and, for two planes, where
their normals' sine is a quarter or less.

**Why the second reading.** `n₁ × n₂` carries the normals' error over
their sine, and `line_holds` bounds a turn only by half the band's zero
over the length. With a sine of `1e-6` and an edge a metre long, the
planes' line is off by `2e-11` where the chord is off by `5e-17`, and it
passes.
