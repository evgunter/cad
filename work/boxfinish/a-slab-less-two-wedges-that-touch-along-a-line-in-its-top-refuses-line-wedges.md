---
id: a-slab-less-two-wedges-that-touch-along-a-line-in-its-top-refuses-line-wedges
kind: issue
title: A slab less two wedges that touch along a line in its top refuses LineWedges Overlap
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
---

**Found** by the unit `a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced`; main
refuses it alike.

The slab is `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5]. Each wedge is a triangle in
`(y, z)` over a range of `x`, and the lump is the wedges united in the order given. `f64`,
default ε, at rest.

Two wedges are enough: (2, 1), (1.5, 1.5), (1.5, 0.5) over [0, 1], and (2, 1), (2.5, 0.5), (2.5, 1)
over [0.25, 0.75]. `slab ∖ lump` refuses `LineWedges { fault: Overlap }` on the line `y = 2, z = 1`
over [0.25, 0.75]. It is owed 54 − 0.1875 = 53.8125: two grooves that leave a ridge between them,
whose crest lies in the slab's top over a part of its length.

**How often.** 19,292 of the 113,350 operations of a small grid of two and three such wedges refuse
with it: `slab ∖ lump`, and some `lump ∪ slab`.

The refusal is typed and says a construction that is not built (four sheets on a line, paired as the
material decides). `work/cleavetail/lumps-meeting-four-sheets-on-a-line-refuse-line-wedges.md`
closed for other documents.

**Done when** the two grooves build in both orders of the wedges.
