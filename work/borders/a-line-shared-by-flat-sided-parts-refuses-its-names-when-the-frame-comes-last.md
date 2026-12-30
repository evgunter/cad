---
id: a-line-shared-by-flat-sided-parts-refuses-its-names-when-the-frame-comes-last
kind: issue
title: Two flat-sided parts that share an edge line inside a square frame refuse their names when the frame comes last
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What a user meets

Three members, all with flat sides and flat ends:

- `a`, a triangle with its tip at the origin and sides of 2.2 along 0 and 18 degrees,
  heights -1 to 0;
- `b`, the same along 18 and 58 degrees, heights 0 to 0.6;
- `f`, a square frame, [-3, 3] squared less [-1.5, 1.5] squared, heights -1 to 0.

So `a` and `b` share the edge line along 18 degrees at z = 0, `a` below it and `b`
above. Their union builds with one shape in four orders. The two with the frame last
(`abf`, `baf`) refuse: "seam vertex lies on one edge line meeting several faces across it
and no seam" (`SeamVertexShape::LineAcrossSeveralFaces`,
`crates/editor-core/src/names/emit.rs`).

Measured on main before PR 12302. It is `tips44_t18_l40_f-10.0` of
`review-probes/two-tips-12302/gen.py` (`gen.py tips 110`) at `dabf7d097d6`, found by the
review of that PR, which does not change it. Which vertex refuses was not traced.

`a-line-across-two-flat-faces-has-no-name-where-their-edge-is-gone` has the same
refusal for wedges that leave a slab's end, in every order. Here four orders name
their table, and how was not looked at.

## Done when

The union is named, alike in all six orders.
