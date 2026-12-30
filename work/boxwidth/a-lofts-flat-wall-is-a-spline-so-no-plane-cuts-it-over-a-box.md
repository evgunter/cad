---
id: a-lofts-flat-wall-is-a-spline-so-no-plane-cuts-it-over-a-box
kind: issue
title: A loft's flat wall is stored as a spline, and a plane's section of a spline is not marched over a box, so no cut of a loft and no flush union certifies
status: open
opened: 2026-12-25
priority: P1
cost: E
---

Rows 1 and 4 of `a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which has the harness.

**What is so.** A loft between two straight-sided sections stores each wall as a spline surface, whatever
its shape. A frustum's four walls are planes, to the last bit of their corners. Where an operation needs
the section of a plane and such a wall, `geom_brep`'s section table marches it, and at a box's scalar it
does not march: `SectionError::NoMarch { scalar: "symbolic" }` (`crates/geom-brep/src/intersect.rs`).

**What it costs.** Every leaf at every width refuses, for:

- a frustum, and a loft with one curved wall, cut by an upright plane (`Split`, `WallSection`);
- the same two united with a block flush under them (`Union`, `GermSectionUnbuilt`), where the wall and
  the block's top meet along the loft's own lower edges;
- the curved one cut on a slant.

A block of the frustum's shape made another way (an extrude, drafted) is not among the documents that
were driven, so what a plane wall would do there is not measured.

**It is not the only cause.** At `f64` the same operations leave their searches' prunes open
(ATTEMPTS' `a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64`), so a cure of this alone
certifies none of them.

**Where the answer belongs is ruled.** A wall that is a plane is stored as a plane (Ev, PR 10347;
`crates/geom-brep/README.md`, C11), and SECTARMS builds it:
`work/sectarms/a-lofts-flat-wall-is-stored-as-a-spline.md`, on `sectarms/a-lofts-wall-is-its-kind`. Over a
box the wall is a plane where the margin on its fourth corner decides so for every member. The curved wall
is `a-plane-does-not-march-against-a-curved-spline-wall-over-a-box`.

**SECTARMS' change is in**, so the frustum's walls are planes. Its documents of rows 1 and 4 have not been
driven again on it.

**Done** when the frustum's documents of rows 1 and 4 are driven again on SECTARMS' change, and the row
says what stops them then.
