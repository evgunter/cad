---
id: a-slab-less-two-wedges-that-touch-along-a-line-in-its-top-refuses-line-wedges
kind: issue
title: A slab less two wedges that touch along a line in its top refuses LineWedges Overlap
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-28
pr: 11971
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

## Closed (2026-12-28)

**Cause.** The two wedges hold an edge each on the line, and share no vertex there. The join cut the
slab's top along each edge by itself, and the strip of no width between the two was no face, so the
sheets on the line paired across it.

**Cure.** Where the operation's own gate decides that the sheets on a line of the result pair against
the material, the operation is done again with such edges parted at each other's ends
(`crates/topo/src/boolean/ops.rs`, `boolean_door`; `boolean/reduce.rs`, `part_in_face`). The strip is
then a face with two sides, which the join already takes out. Where the second run refuses, the
first refusal is the answer. An open question starts no second run.

The two grooves build in both orders of the wedges
(`crates/sweep/tests/two_lines_of_one_solid_in_one_face.rs`), and so does `slab ∖ lump` at every
lump of the grid. What still refuses there is `lump ∪ slab` at 1,392 lumps. Why was not traced, and
`a-lumps-own-contact-goes-stale-when-a-slab-cuts-it` has it as a lead.
