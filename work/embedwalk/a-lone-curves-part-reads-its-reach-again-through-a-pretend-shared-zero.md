---
id: a-lone-curves-part-reads-its-reach-again-through-a-pretend-shared-zero
kind: issue
title: plane_part_corners asks the curve reading for a lone curved edge's side by passing the edge as shared, and recomputes the curve's reach the reading already computed
status: open
opened: 2026-12-10
priority: P4
cost: E
---


## Finding

Review of PR 8904, 2026-12-10. `injective::plane_part_corners`
(`crates/topo/src/injective.rs`) reads a cell whose one boundary
feature is a curved edge `e` as
`present_curved(piece, e, None, &[e], &[], band)`.

- **The pretend-shared zero.** `e` is passed as a near edge, so the
  curve reading takes it as its zero (`sharing`). `Zero::Curve` is the
  only place the reading leaves the face's side. Nothing about the
  partner is read there: the zero's sharing is a device for getting
  the side out.
- **The duplicated reach.** `face_side_of` then recomputes
  `sliced(c.form.chart(), axis, c.t)`, the curve's reach over the
  columns. `graph_read` already computed that value as `g`, with the
  same expression. Its rounding is the same, so nothing is unsound;
  the value is just computed twice.

Carrying the side and `g` out of `graph_read` and `present_curved_as`
(on `Graph`, and on `Curved` or a sibling of `Zero::None`) would
remove both. That touches the eight `Curved` constructors and the
`Graph` returns, which is why PR 8904 did not do it.
