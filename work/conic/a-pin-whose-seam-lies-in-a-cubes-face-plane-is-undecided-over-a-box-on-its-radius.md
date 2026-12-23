---
id: a-pin-whose-seam-lies-in-a-cubes-face-plane-is-undecided-over-a-box-on-its-radius
kind: issue
title: A pin whose seam lies in a cubes face plane is undecided over a box on its radius: its on-carrier gap has no first-order reading, so it reads the box
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [a-placed-copys-on-carrier-gap-reads-a-millionth-wide-where-every-member-reads-zero, delete-the-box-scalar-sweep-leaf-switch]
---


Found by `boxfinish/a-turned-pins-census-over-a-real-box`, on a scratch
merge of the switch's deletion with main (`05b661ad1c`) and that unit's
two prototype fixes. **It takes a certificate main gives.**

**The case.** An upright pin of radius 0.5 and height 2 on the axis
`(0.2, −0.1)`, beside a unit cube with a face in the plane `y = −0.1`:
the pin's axis and both its seams lie in that face's plane at every
radius. Main certifies ± 1e-4 on the radius in one leaf. With the gate at
the body's own node the leaf refuses, at ± 1e-4 and still at ± 1e-6. The
same pin with the cube moved 0.05 along y certifies at ± 1e-4 and ± 1e-3.

**What reads wide.** `curve_carrier_gap`, `[0, 5.0e-4]` and `[0, 2.0e-4]`
at ± 1e-4, first order in the box. The read door has no first-order
reading of it (measured). Inferred: the point's foot was found by a
search, so its value has no expression (ERROR-DESIGN E12, the frontier). It is asked at two
places: the curve pair's ends (`geom_brep::curve_pair`, `Span::read`) and
the point-in-solid ray against a curved edge
(`topo::solid_contain::curved_edges::passes`), which also reads
`curve_carrier_clear` `[0, 4.0e-8]`.

**Not traced:** which searched foot it is, and whether a circle's closed
foot would answer. The nearest row is
`a-placed-copys-on-carrier-gap-reads-a-millionth-wide-where-every-member-reads-zero`,
the same predicate at a placement's slide; it may be one cause.
