---
id: an-edge-on-a-slanted-cut-is-read-off-its-plane-by-the-width-of-the-planes-stored-point
kind: issue
title: An edge on a slanted cut is read off the cutting plane by the width of the plane's stored point along it, where a corner of the body is toleranced
status: open
opened: 2026-12-27
priority: P3
cost: M
---

**No body on main is known to lose a certificate by this.** It was found by holding a split's plane at the middle of the body that it cuts, which did not land for that reason (`a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre`). It bears on anything that stores a plane at a point that moves along the plane with a toleranced size.

## The reading

The check that a cut edge lies on the cutting plane (`CertifyRead::OnSurface2`, `crates/geom-brep/src/certify.rs`) reads `n·(p − o)`, with `p` on the edge and `o` the plane's stored point. The true distance is zero. Where `o` moves along a slanted plane with a size of the body, each of its coordinates is as wide as that motion, and only the symbolic form shows that the widths cancel in the product.

A 10 m block with one corner's x toleranced, cut by a plane of normal (0.48, 0.6, 0.64) held at its point nearest the middle of the block's extent, at ε 1e-9:

| The corner | Range | The reading |
|---|---|---|
| tied with another for the block's side | ±1e-6 | ±8.6e-7 |
| the same | ±1e-3 | ±1.1e-3 or ±8.6e-4, by how the point is written |
| standing 1 m out alone | ±1e-3 | ±8.8e-8 |

- **The tied corner** falls only as fast as the range, so splitting helps only once the range is near ε. The extent is `max(10, w)`, which nothing decides over the range.
- **The lone corner** should clear on smaller leaves by its size, if it falls with the square of the range; that was not run. `work/boxfinish/a-corner-typed-in-rounded-coordinates-reads-off-its-line-by-the-square-of-the-box.md` has a reading at the same check that falls so.
- The mean of the vertices, which has no `max` in it, reads ±5.1e-8 and ±8.8e-8 on the two at ±1e-3.
- With the whole side or the height toleranced, or with the plane upright at 30° or square, the same construction certifies in one leaf.

Not traced: which limit stops the symbolic form.

**The rows** are `probe_oblique` in `crates/editor-core/tests/a_body_cut_twice_certifies_over_its_box.rs` on `oneround/a-splits-plane-in-the-box-wip`, a scratch branch.

**Not this**: the same block on main with the tied corner, cut by a plane of normal (0.6, 0, 0.8), certifies on no leaf either. That is `EntersRead::Enters`, which reads zero at the nominal and takes a side beside it. Which directions it reads there was not traced.

## Done when

The limit is named, and either the tied corner's skew cut certifies with the plane held at the middle, or it is said why it cannot.
