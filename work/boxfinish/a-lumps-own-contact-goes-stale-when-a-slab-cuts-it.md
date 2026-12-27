---
id: a-lumps-own-contact-goes-stale-when-a-slab-cuts-it
kind: issue
title: A lump's own contact record goes stale when a slab cuts the lump along the line it touches itself on
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** by the unit `a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced`; main
refuses it alike.

The slab is `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5]. Each wedge is a triangle in
`(y, z)` over a range of `x`, and the lump is the wedges united in the order given. `f64`,
default ε, at rest.

| wedge | `(y, z)` | `x` |
|---|---|---|
| 1 | (2, 1), (2, 0.75), (2.25, 1) | 1.375 to 2 |
| 2 | (2, 1), (2.5, 1), (2, 1.5) | 0.625 to 1.5 |
| 3 | (2, 1), (1.5, 1.5), (1.5, 0.5) | 1.375 to 1.5 |

`lump ∩ slab`, `slab ∩ lump` and `lump ∖ slab` all refuse `CarryRefused { row: Carried,
refusal: Stale }`, so no order of the operands builds it.

It may be the witness that
`work/heldrecords/a-carried-records-section-vertices-are-not-named-in-the-booleans-division.md`
asks for. **Not traced.**

**Done when** the three operations build, and the parts add up to the lump.

## A lead (2026-12-27, not followed)

A union refuses `CarryRefused { row: Carried(A), refusal: Stale }` in 1,392 of 22,670 lumps of two
or three wedges united with the slab, once their lines are parted
(`a-slab-less-two-wedges-that-touch-along-a-line-in-its-top-refuses-line-wedges`). They then refuse as
they did before, `LineWedges`, since the first refusal speaks. The least: (2, 1), (1.5, 1.5),
(1.5, 0.5) over [0, 1], (2, 1), (2.5, 0.5), (2.5, 1) over [0, 1], and (2, 1), (2.75, 0.5),
(2.75, 1.25) over [0, 0.5].

The record there is two edges of the lump that touch along the line. The output's merge takes one of
them into a face, the wedge's flush top with the slab's, and the other's piece bounds that face. The
carry's landing (`boolean/records.rs`) finds the pair *incident* and not one cell, so it does not read
the touch as held by structure, reads the two apart elsewhere, and says that the record is stale. What
was not looked at: whether an edge merged into a face that the other bounds is the touch held, in every
case.
