---
id: geom-brep-spells-a-third-bernstein-product-and-a-factorial-binomial
kind: issue
title: geom-brep spells a third Bernstein product and a factorial binomial
status: open
opened: 2026-12-23
priority: P2
cost: E
---

`geom_core::spline::derivative` states the product of two Bernstein rows
once, over a table of exact binomials (PR 9822). Two spellings are left in
geom-brep:

- `curve_face/line_patch.rs`, `times`: a product of two patches, which forms
  each weight from four `binomial` calls and divides by two more.
- `pcurve_cache/patch.rs`, `binomial`: `n!/(k!(n−k)!)` in `f64`, exact only
  while the factorials are (to 22!).

A patch's product is the row product along each direction, so both can read
the table. Found by PR 9822's review. How much time either costs was not
measured: the daily counts' four bodies do not reach them.
