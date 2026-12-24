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

## Owed

Cuts placed so that the seam is no place of its own: each read against a reference on
the rim that no cut stands opposite, or their order round the rim read by turns from one
of them (`geom_brep::Azimuth`, C4). Two cuts that are one place are one cut before any
order is asked.

**Closes when** the document above certifies a leaf of positive width.
