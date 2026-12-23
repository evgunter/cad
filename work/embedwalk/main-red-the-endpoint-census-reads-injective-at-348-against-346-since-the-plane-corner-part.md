---
id: main-red-the-endpoint-census-reads-injective-at-348-against-346-since-the-plane-corner-part
kind: issue
title: main red: the endpoint census reads injective.rs at 348 against its pin of 346 since PR 8904's face_side_of
status: closed
closed: 2026-12-12
opened: 2026-12-10
priority: P1
cost: E
---


## Finding

Found by EMBEDSMOOTH's lane `embedsmooth/tangent-seam` (PR 8900) and its
review on a merge with main `2ec87308a4`:
`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
reads `crates/topo/src/injective.rs` at 348 (123 asking) against its
roster's 346 (`crates/geom-core/tests/certified_endpoint_census.rs:835`,
re-pinned by `b8eb07bf23`). The whole-file `.lo()`/`.hi()` count is the
same on main and on PR 8900's merge, so the two are main's.

They are PR 8904's (`fad9409eb9`, `embedwalk/plane-corner`),
`face_side_of` in `injective.rs`: `lo.max(g.lo())` and `hi.min(g.hi())`,
the cut of a cell's rows at the far end of a curve's reach `g`
([`sliced`]). `g` is filtered by `Real::is_bounded`, not
`is_certified()`, and the site's doc argues that the part lies on the
face's side of the reach but not what an uncertified reach's ends
mean there. So the disposition is the owner's to write: whether taking
the reach's far end is outward at every width (a cut that only keeps
more of the cell), and if so, the roster's prose for `face_side_of`
and the row moved to 348.

## 2026-12-12: dispositioned on main

Main's roster now names `face_side_of`'s curve reach in `injective.rs`'s
prose (`e45ea0e9ee`), and the census is pinned past it, so nothing is left
here.
