---
id: a-round-bar-notched-part-way-does-not-unite-with-its-notch
kind: issue
title: A round bar, tube or bore notched part-way along refuses the union with the piece cut out of it
status: open
opened: 2026-12-26
priority: P2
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

## 2026-12-29: every union builds, at the right volume, and keeps the notch's outline

From SPLICE's elbow lane, on main `1e0d0553fc` with PR 12142: the bar, the tube, the
square block with a round bore and the pipe swept along two lines, each less the bricks
y > 0.1, x > 0.1, x < -0.1 and the whole width, over 0.3 < z < 0.6 and below z = 0.4, and
united again in both orders. **All 64 unions build at 1e-6, 1e-9 and 1.37e-12**, to within
3e-16 of the body's own volume, and each passes tier 3. What cured them was not looked for.

**The census is not the body's own**, so the row stays open, at P2 since nothing refuses
and no body is wrong. The bar has 4 vertices, 6 edges and 4 faces:

| the brick took, over 0.3 < z < 0.6 | the union of the bar's parts |
|---|---|
| y > 0.1 | 8, 10, 5 |
| x > 0.1, x < -0.1 | 10, 13, 5 |
| the whole width | 8, 14, 8 |

The notch's outline stays on the wall as edges between faces of one cylinder. By reading,
that is `merge_faces.rs`'s stated limit: a curved run whose surgery the inventory does not
hold is left unmerged and reported. A square loft united with its notch comes back to its
own census (`a_cut_loft_unites_again.rs`), so the surgery is there for some walls. Which
stop this one meets was not traced.
