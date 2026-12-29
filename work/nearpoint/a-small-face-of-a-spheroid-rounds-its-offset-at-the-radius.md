---
id: a-small-face-of-a-spheroid-rounds-its-offset-at-the-radius
kind: issue
title: A small face of a large spheroid reads its anchor's offset to an ulp of the radius
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`[geom-brep.face-anchored.shape]` asks that a face's anchor's offset from
its surface be computed from the stored data without rounding at the
datum's distance. A spheroid's is not.

A spheroid's face is read on its sphere (`crates/geom-brep/src/props/curved/spheroid.rs`,
`Stretch::point`): each vertex is carried back along the axis by its
height from the centre times `a/c − 1`, and `sphere_offset` then reads the
carried points. The offset it reads is exact, of points that have rounded
at the height, so it is off by about an ulp of the radius. The shape term
is off by that times the face's area: about `2e-11` m³ for a metre patch on
a spheroid of 200 km, by the arithmetic and not measured. At equal radii
nothing is carried and the sphere's reading stands.

An `Interval` reading encloses the rounding, so no verdict is wrong; it is
wider than the face's own size asks for, as the sphere's was before
`a-sphere-faces-flux-cancels-r-times-its-area-against-its-vector-area`.

The offset itself is a rational reading of the stored data: with `q` the
point from the centre and `h` its height, `|q|² − h² + (a/c)²·h² − a²` over
`|pulled| + a`. It needs a posed scalar of its own beside
`Real::sphere_offset`, exact in `geom_core::exact` and known to `Sym`.
