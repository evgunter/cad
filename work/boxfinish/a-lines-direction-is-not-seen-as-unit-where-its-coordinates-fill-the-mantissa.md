---
id: a-lines-direction-is-not-seen-as-unit-where-its-coordinates-fill-the-mantissa
kind: issue
title: A line's direction isn't seen as unit over a box where its coordinates fill the mantissa, so a kept line's far end is left off its plane
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by PR 10113 (an edge keeps the line it holds), on its author's grid.

**What is there** (measured). A prism on `(0.0123, 0.0345)`, `(1.0712,
0.0291)`, `(1.2512 + t, 1.0333)`, `(0.1312, 0.9712)`, one metre high, cut by a
leaned plane, with `t` a box of `± 1e-5`, `± 1e-4` or `± 1e-3`. With every line
redrawn it splits. With a line kept it refuses: `edge_line_holds` is left
undecided on the cut plane's height at the line's far end, `[0, 5.3e-8]` at
`± 1e-4`, growing with the square of the box.

**Why.** The far end of a kept line is `foot + d·(across·d)`. That is the
vertex, for a line through both, only where `|d|² = 1`, and for these
coordinates `|d|² − 1` is itself left open, `[0, 7.9e-8]`. With short
coordinates (`0`, `1`, `1.25 + t`) it is shown. Which limit the algebra meets is
not traced. A chord needs no such identity: its length is the root that its
direction is divided by.

**What it costs.** 3 of 64 posed splits. The certificate reads the same far
end, so a looser pick would only move the refusal there.

**Tried, and no better** (splits that build, of 64; today 41, chords 44): each
distance asked on its own, 41; the length as `√(|a|² − |a × d|²)`, 13; the
stored span kept where it still ends at its vertices to rounding, 41.

**Not this row's.** Where the cut turns with such coordinates, chords refuse
as well, at limb 2 or at the plane.
