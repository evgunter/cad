---
id: a-union-on-a-shared-rim-never-certifies-over-a-box
kind: issue
title: No union on a shared rim certifies over a box: a cut at the rim's own seam reads its angle as anywhere in a whole turn, and the cuts have no order
status: open
opened: 2026-12-24
priority: P1
cost: M
---

**Measured**, on main `802d4c8a8a` and on the branch that files this, alike. A rod of
radius 1 and a half ball on its cap, both revolved about one axis, built as a document.
At `f64` the union builds. At `Interval`, at the document's own point, a box of no
width, the union refuses:

> whether a face of each solid ends on one circle is undecided: enclosure
> `[-6.283185307179589, 6.28318530717959]` (`RimWedgeRead::CoverOrder`)

Driven over the rod's length, by widths from `2.5e-10` to `0.2` at the shipped
settings, no leaf certifies and the union is the deciding node of each.

## Why

`crates/topo/src/rim_wedge.rs` `locus_param` gives a point of the rim its angle in
`[0, τ)`: `th − τ·⌊th/τ⌋`. A rim that is an edge has its vertex at its own seam, angle
0. Over an enclosure that angle is a little either side of 0, the floor is `[−1, 0]`,
and the angle comes out as `[0, τ]`. `sort_params` then cannot order it against the
same vertex read from the other face. `reach_as` cuts the rim at every vertex on it, so
every edge that closes on itself brings such a cut.

`locus_param`'s doc says that its readers do not mind which side of the seam a point
lands on. That holds of a value, and not of an enclosure that holds both.

`work/pcert/topo-reads-angles-off-the-geometry-without-a-stated-reference.md` lists
the function, for the rule (C4) that it breaks and not for this effect.
`work/onecopy/rim-wedge-reduces-angles-by-a-floor-of-the-value.md` is about the floors
themselves, `Touch::holds` among them. Another reduction alone does not cure this: a vertex at
angle 0 is on the cut of the arctangent and on the window's end at once.

That stop is gone (`boxfinish/a-rims-cuts-have-an-order`): the rim is read round from
one of its cuts, and two cuts at one place are one before any order is asked. The glue
door reads the rod's rim over a box as at a point
(`a_rims_reading_decides_over_a_box`). The union does not certify yet.

## What stands behind it

**Measured** at `Interval`, the rod's length in a box from no width to `1e-10`, with the
half ball and with a bell on its cap, in both orders. Each stop is a reading that a value
decides and an enclosure about zero does not.

- **The half ball**, `CurvedPierceUnsupported`. `touch_inside`
  (`crates/topo/src/boolean/reduce.rs`) asked whether a stretch holds an end that is the
  stretch's own bound (`TouchInStretch`), where the answer could not count. It asks only
  where it can. **Gone with the unit above.**
- **The bell**, `JunctionEndUnread` (`Closed`). `junction_window` picks which end of an
  edge is at the junction by which is nearer (`JunctionWhich`). The edge is the rim, closed,
  with both ends there. **At `f64` a rounding of `2.4e-16` picks the start**, and the arm
  written for a closed edge is not reached.
- **Both**, `LineMaterialUnread` (`Unplaced`): a weight that is an enclosure about zero has
  no spread. That is
  `a-weight-of-exactly-zero-keeps-its-spread-at-f64-and-has-none-over-a-box`, which this
  document drives.

PR 10819 cures the last two. **With it merged in, all four unions build** at `Interval`,
in a box of no width. A leaf of a driven document has not been tried.

## What a union that builds still leaves open

**Measured** on that merge, the readings each union leaves open in the box and not at
`f64`, alike in both orders. None is a reading of the rim (`RimWedgeRead`). Whether each is
superseded by an answer, or left live for the drive to split on, is not traced.

| | the half ball | the bell |
|---|---|---|
| `StretchReadingRead::Order` (`crates/topo/src/boolean/stretch_reading.rs`) | 202 | |
| `StretchRead::Order` (`crates/geom-brep/src/curve_face/stretch.rs`) | 10 | |
| `PairWindowRead::Recedes` (`crates/geom-brep/src/curve_pair/pose/window.rs`) | 4 | |
| `EdgeFacePose::Clearance` | 4 more than the 7 at `f64` | 10 |
| `EndRootRead::Spread` | | 23 |
| `EndRootRead::Run` | | 1 |

**Closes when** the document above certifies a leaf of positive width.
