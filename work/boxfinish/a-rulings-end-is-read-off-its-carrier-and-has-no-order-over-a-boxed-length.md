---
id: a-rulings-end-is-read-off-its-carrier-and-has-no-order-over-a-boxed-length
kind: issue
title: A ruling whose length is boxed has no order at its end at plain Interval, since the end's point is read off the carrier and not its vertex
status: open
opened: 2026-12-25
priority: P3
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

**No document driven hits it.** A drive replays at `Sym<Interval>`, where the end's `−L + L` is
zero by its form. A rod whose length `L = 2` is a free variable, with a 60° flare of tube radius
0.5 on its cap, was replayed on 2026-12-25 over `L ± h`: the union builds at `h` = 1e-10, 1e-8,
1e-6, 1e-3 and 0.1. At `h` = 1 it refuses, on another reading (`JunctionEndUnread`,
`NearBoundary`). So the fault is met by a caller of the door at plain `Interval`, rows among
them. Turned by 0.3 rad about an axis across it,
it builds too, at `h` = 1e-6 and 1e-3. With the radius free by 1e-6 in place of the length no
`Order` is open either; that union refuses later, at `CertifyRead::TangentGapHullSup`.

**Owed, if a document is found.** The end's point handed in from its vertex. The certificate
holds the vertex and the carrier's end together within the band only, so the form's slope
there would owe a charge for that difference, which the door does not take today.

**Closes when** the right-hand column reads as the left.
