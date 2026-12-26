---
id: main-red-a-far-rings-meridian-is-read-by-a-closed-form-that-its-row-says-reads-nothing
kind: issue
title: "Main red at 1e-9: a 450 m ring's meridian three kilometres out is read by a closed form now, and the_closed_forms_answer_where_the_enclosure_alone_refuses says nothing reads it"
status: open
opened: 2026-12-26
priority: P1
cost: E
---

Found by `sectarms/a-loop-on-a-spline-chart` (PR 10689), which changes
nothing that the row reads. On main `149c3065061`, at ε 1e-9:

`crates/geom-brep/src/within_band/rows.rs:487`,
`within_band::rows::the_closed_forms_answer_where_the_enclosure_alone_refuses`,
fails for the ring at `(3000, −3000, 3000)`, radius 450, tube 0.3, at `f64`,
"kept by a closed form":

- found: outer equator, inner equator, **meridian**, small circle, tilted
  great circle;
- the row's own list: the same without the meridian, which it holds as read
  by neither.

It passed on that branch with main `ffb074ce386` merged, earlier the same
day. Not read: which merge
moved it, and whether the closed form's bound on the meridian is sound there.
The row's last lines say that limb 2's bound at that pose is under the
carrier's own width.

**The merge, by bisection (2026-12-26):** green at `fd7b8c17a34`, red at the
next that touches the crate, `6b26d0a235c`, PR 11570 ("Nine world-difference
decisions lose their rounding charge"). Whether the reading is sound without
the charge is still not read. The same red is filed as
[[main-red-a-far-long-torus-meridian-is-kept-by-a-closed-form-now]].

## Done when

The merge is named, and either the closed form's answer there is shown sound
and the row's list takes it, or the reader refuses it again.
