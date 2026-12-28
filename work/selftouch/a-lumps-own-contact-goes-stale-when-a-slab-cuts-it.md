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
