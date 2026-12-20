---
id: a-tangency-beside-a-spline-face-is-not-carried-across-its-spans
kind: issue
title: Beside a spline face a seam or a wedge end the stations agree on is never carried across its spans, so it earns no class and no Tangent mark
status: closed
opened: 2026-12-15
priority: P1
cost: M
closed: 2026-12-20
---


## What

Beside a spline face the whole-edge fold lets a crease the stations
agree on stand only where a bound on how far the faces' normals turn
carries its sine across every span (`WedgeWalk::covers`,
`crates/geom-brep/src/edge_wedge.rs`). A seam or a wedge end gets no such
carry: `WedgeWalk::spanned` escalates it at `WedgeRung::Span`, unread,
whatever the bound, and check 4 leaves the edge `Unmarked` with no class
(`crates/topo/src/validate.rs`, `wedge_reading`). So a G1 loft or sweep
junction beside a spline face is never marked `Tangent`, and D1's
jet-determinate test is not applied there (C7,
`crates/geom-brep/README.md`).

## Why a normal bound is not enough

A tangency of the whole span is the dihedral staying within D1's band
between stations. A rate bound from a station read smooth only says the
sine grows no faster than the faces' normals turn, which over any span of
positive length is far past the band. Review A of PR 9344 built the
counterexample a cosine carry certified: the wall
`(u, v, v·f(u) + c·v²)` on the floor, `f` the quadratic spline on knots
`i/8` with controls `0, a, −a, …, 0`, tangent to the floor at every
station and creased by up to `±a/2` between them, its sign turning at
each. At `a = 0.02` the crease is `0.57°` and the carry read it `Tangent`
(`Seam { bend: Determinate }`). The same wall pins this row's interim:
`a_tangency_beside_a_spline_face_is_never_carried`
(`crates/geom-brep/src/edge_wedge.rs`). The bend enclosure PR 9344 first
built (`κ_rel` as the difference of the faces' principal sums) has the
same root: Meusnier's identity holds only where the normals are parallel.

## Owed

An argument that the faces stay tangent within the band across a span,
for instance an enclosure of the dihedral itself over the span's image
(both faces' normals bounded over a shared parameter of the edge, not a
rate from the stations), or the tangency certificate's own tube
(`TangentIntersection`, C7) extended to a spline face. With it,
`WedgeWalk::spanned` lets a seam or an end stand where the argument
holds, and the bend's enclosure can return on top of it.

**Closed 2026-12-20 by PR 9514**, the whole-edge contact reader.
