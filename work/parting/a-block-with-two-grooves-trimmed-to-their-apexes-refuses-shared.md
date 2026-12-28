---
id: a-block-with-two-grooves-trimmed-to-their-apexes-refuses-shared
kind: issue
title: A block with two grooves from below, trimmed to the height of their apexes, refuses EdgeInFace Shared
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** by BOXFINISH's lane on which operand faces a face holds, counting the refusals of a drawn family of grooved bars.

A block with V-grooves cut into it from below, trimmed by a box to the height of their apexes. With one groove it builds, and the top is in two halves that touch along the apex. **With two it refuses** `EdgeInFace { gap: Shared }`.

The least document: the profile, in `(y, z)`, `(0,0) (0.8,0) (1,1) (1.2,0) (2.8,0) (3,1) (3.2,0) (5,0) (5,1.5) (0,1.5)`, 2 long in x, less the box over `y` −2 to 8, `z` 1 to 3, `x` −1 to 3. By hand it is three pieces of top.

**How common.** Of 1,473 operations of the family (4 to 7 columns, a groove under each with even odds, steps at the trim's height), 620 refuse: 566 `Shared`, 46 `Unplaced`, 8 `LineWedges { Overlap }`.

**Not traced.** `slit::part_riders` reads every edge again after each division, and `Shared` is also what it says of an edge that lies in several faces.

**Done when** the two-groove block builds with three pieces of top, from every first corner of its profile, and the family's `Shared` refusals are gone or each has a reason.
