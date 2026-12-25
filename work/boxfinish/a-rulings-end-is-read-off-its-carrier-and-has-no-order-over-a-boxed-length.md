---
id: a-rulings-end-is-read-off-its-carrier-and-has-no-order-over-a-boxed-length
kind: issue
title: A ruling whose length is boxed has no order at its end, since the end's point is read off the carrier and not its vertex
status: open
opened: 2026-12-25
priority: P1
cost: M
---

`geom_brep::curve_face::end_root::local` reads a line's end as `origin + dir·t`, `t` the span's
own end. Where the edge's length is boxed the point takes that whole width, though its vertex
holds the point exactly. The surface's slope there should vanish at a junction, and reads as wide
as the box: the first coefficient is in band (`EndRootRead::Order`) and the window refuses.

**Measured**, 400 drawn poses each, a wall's ruling against a torus and a ball it ends on, and an
elbow's against its bend. Radii and angles boxed, the length exact, and the other way round:

| relative width | only the radii and the angle | only the length |
|---|---|---|
| 1e-8 | 0 of 1,200 refuse | 809 of 1,200 refuse at `Order` |
| 1e-6 | 11 of 1,200 refuse, at `Spread` | 1,146 of 1,200 refuse at `Order` |

So a rod whose length is a parameter, with a flare on its end, will refuse here at any box as
wide as the band. Read from the door and not driven by a document.

**Owed.** The end's point handed in from its vertex: `topo`'s `junction_window` has it.

**Closes when** the right-hand column reads as the left.
