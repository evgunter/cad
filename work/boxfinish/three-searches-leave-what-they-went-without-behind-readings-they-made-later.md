---
id: three-searches-leave-what-they-went-without-behind-readings-they-made-later
kind: issue
title: Three searches put what they went without on the record behind readings that they made later
status: open
opened: 2026-12-26
priority: P2
cost: M
---

The drive goes by the first reading that a node leaves open (`editor_core::drive`): one that a smaller box may
decide splits the box, and a sliver refuses the leaf whole. So a question that a split settles must not stand
behind a later one's sliver. PR 11247 and PR 11656 each cured one that did. Three searches hold the undecided
tests that they went without (`Wanting`) and leave them where they refuse, behind whatever else they put on the
record on the way. They were found by reading, and then drawn: each undecided reading was logged as it was
asked, and each box bisected to depth 6, by the record's first opening and by the first one asked. The scalar was
a plain `Interval`, and the bisecting a probe's and not the drive's.

| the search | left at the end | what stands ahead of it | drawn |
|---|---|---|---|
| `curve_face::cross`, a refusal's windows (`cross.rs`, `Standing::rests`) | the readings that each window holds | `WindowRead::Gap`, where `finish` places a window on the span | **it refuses boxes that split** |
| ~~`curve_face/composite/walk.rs`, a piece that refuses~~ | what the piece went without | the readings of the crossing and its slope in the same visit | 200,000 spans: 11 in another order than asked, none of which certifies any part when split |
| `topo/src/spline_region.rs`, `none_within` | the balls that no cell was shown past | the trim's side of each cell, `trim.place` | by reading only |

**`cross`'s windows.** Of 200,000 conics against a sphere, a wall, a cone and a torus, at least 87 boxes are
refused whole that certify in part when split by the first reading asked. In most of them more than a quarter
certifies, and often all.

**The reach.** Every such box wider than 3e-7 has a wall of a radius under 1e-7. At ordinary sizes they are up to
about 56 ε wide, as a circle of radius 36 m or more against a torus. No document is known to reach one.

**The rule** is not one of positions: see
`a-sliver-asked-first-refuses-a-leaf-that-the-reading-behind-it-would-settle`. One cure is to hold for both.

**Closes when** `cross` and `none_within` leave no leaf refused for a later sliver where what they went without
may be settled by a smaller box, with a row, or this row says why that cannot happen there.
