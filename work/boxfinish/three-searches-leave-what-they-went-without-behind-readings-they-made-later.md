---
id: three-searches-leave-what-they-went-without-behind-readings-they-made-later
kind: issue
title: Three searches put what they went without on the record behind readings that they made later
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**Found by reading, no pose found.** The drive goes by the first reading that a node leaves open
(`editor_core::drive`): one that a smaller box may decide splits the box, and a sliver refuses the leaf whole.
So a question asked first has to stand first. PR 11247 and PR 11656 each cured one that did not. Three searches
hold the undecided tests that they went without (`Wanting`) and leave them where they refuse, behind whatever
else they put on the record on the way:

| the search | left at the end | what may stand ahead of it |
|---|---|---|
| `curve_face::cross`, a refusal's windows (`cross.rs`, `Standing::rests`) | the readings that each window holds | the other windows' own readings, and `WindowRead::Gap` where a window is placed on the span |
| `curve_face/composite/walk.rs`, a piece that refuses | what the piece went without | the readings of the crossing and its slope in the same visit |
| `topo/src/spline_region.rs`, `none_within` | the balls that no cell was shown past | the trim's side of each cell, `trim.place` |

A leaf is refused whole for this only where the later reading is a sliver at every width and the earlier one is
not. That was not looked for here. A draw of 40,000 conics against faces over a box shows slivers ahead of
readings that a smaller box may decide in `cross`, `WindowRead::Gap` most often the later one, but not which of
them was asked first, nor whether a smaller box would answer.

**The door:** `geom_core::k_stats::read_behind` leaves one reading where the run behind it began. A search that
holds several needs the same of a `Wanting` that it fills on the way.

**Closes when** each of the three leaves what it went without where it first asked it, with a row, or this row
says why the order cannot matter there.
