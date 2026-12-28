---
id: a-round-bar-notched-part-way-does-not-unite-with-its-notch
kind: issue
title: A round bar, tube or bore notched part-way along refuses the union with the piece cut out of it
status: open
opened: 2026-12-26
priority: P0
cost: H
---

Found by the STEP round-trip survey (2026-12-26), which asked whether a body
unites again with what was cut out of it.

## What

A round bar (radius 0.25, 2 long, along z) less a brick, and the bar's common
part with that brick, both build. **Their union refuses** where the brick takes
one side of the bar over 0.3 < z < 0.6, so that it cuts a notch with bar above
and below it:

| the brick takes | refuses |
|---|---|
| y > 0.1 | `CurvedBooleanUnsupported { kind: Cylinder }` |
| x > 0.1, x < -0.1 | `Join(BooleanJoin(SectionLoopUndecided))` |
| the bar's whole width | unites |

The same at ε 1e-6, 1e-9 and 1.37e-12, on the bar, on a tube, on a square block
with a round bore (the notch opening the bore), and on a pipe swept along two
lines. The same notch in a plain square block unites, and so does a notch that
runs out at the bar's end (z < 0.4).

The two refusals follow which way the notch faces, and the bar's one seam and
its rims' starts do not turn with it, so one of the two is probably about the
seam. Neither is traced, and neither is the door that raises the first
(`crates/topo/src/boolean/join.rs` raises it in several places).

`a-loft-notched-does-not-unite-with-its-notch` is the same pose on a spline
wall: a notch that leaves a closed rim inside one wall. It refuses with the
same first variant, so one cure may serve both.

## Done when

Each body of the table unites with its notch, in both orders, to its own
volume and census at the three ε.

## Native, and not new (2026-12-26)

The smallest case is the bar alone: a circle extruded, a rectangle extruded, and
the three Booleans, with no STEP and no pipe. Main of today (`8616bfd98a1`) and
main of 5 December (`59aa1595ad9`) give the same three refusals at ε 1e-9, in
both operand orders. Older mains were not tried.
