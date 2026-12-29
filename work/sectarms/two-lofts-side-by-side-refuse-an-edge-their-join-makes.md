---
id: two-lofts-side-by-side-refuse-an-edge-their-join-makes
kind: issue
title: Two lofts built apart that share a side wall do not unite: the join makes an edge that no row on a wall certifies
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-25
---

The square barrel of half widths 1, 1.25 and 1, and a loft built apart whose
left wall is the barrel's right one
(`crates/sweep/tests/two_loft_walls_on_one_net_read_as_one.rs`,
`lofts_sharing_a_wall_unite_subtract_and_do_not_overlap`). Their differences and
intersection build. Their union refuses with the barrel first (the test
stops there, so the other order is not read), at 1e-9 and at 1e-6:

```
Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: Row {
    surface: SurfaceKey(3v1), refusal: Image(Some(MapResidual)) } })))
```

The join makes an edge and asks a row for it on a face's surface, and the
image tried there misses the edge.

Until PR 10392 the same union refused earlier, at the shared wall's own
spline edges (`GermEdgeCarrierUnsupported`): the join now matches a germ along
a spline edge of both solids with the edge's other end, and goes on to this.

**Not traced:** which edge it is, and whether the surface is one that the edge
lies on (then its image is chosen wrong) or one that it does not (then the
join asks the wrong face).

The same refusal is stop 16 of
`work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`, for a loft's own
halves; this row holds the pose of two lofts built apart.

Done when that row's union builds to the two volumes' sum.

2026-12-25: answered. The edge is each side edge of the shared wall, and
the surfaces are the ones it lies on. The join copies the edge, the second
copy run back, and stated it by the row it had: a function of the curve's
parameter, which running back negates. `chord_join::run_back` restates the
row with the curve (`geom_brep::Pcurve::run_back`). The union builds in both
orders to the volumes' sum, in 8 faces.
