---
id: a-grown-chamfers-far-feet-can-meet
kind: issue
title: A chamfer with no closed form can run into a far part of itself, and nothing reads it
status: open
opened: 2026-12-29
priority: P0
cost: M
refs: [a-grown-chamfers-region-is-not-kept, a-grown-bands-far-parts-are-not-read-against-each-other]
---

A ball's contact says where its centre is, so two stations of a fillet never
share one. A flat's foot says nothing of the kind: two stretches of one edge
may carry their feet to the same place on a support.

## Witness

Two rods of radius 10 mm, square to each other, their axes 4 mm apart, joined:
`x² + y² = 100` and `(y − 4)² + z² = 100`. The rim is one closed edge. It
passes `(±8, −6, 0)`, and runs along z there, so that the plane square to it
is `z = 0` at both. In that plane the second rod shows its ruling `y = −6`,
and the feet on it come toward each other along that line. They meet at
`(0, −6, 0)` at the setback of 8 mm.

`geom_brep::growth::grow` returns `Ok` there at 8.5, 9 and 11 mm, as at 7.5:
its chord and its fold are both clear, 12.6 and 2.8 mm at 9. So the request is
refused as a chamfer that is not built (`ChamferArmUnsupported`), where the
truth is that there is none. A chamfer carved on the word of this growth would
be a wrong body; none is carved today.

## What is missing

The reading of `crates/geom-brep/src/growth/apart.rs` is of two balls, and
does not carry over: a flat has no centre two radii off, and it may first be
met at a foot. What it would read is not kept either. `growth/flat.rs` carries
the two feet through every setback on the way and keeps only the last
(`a-grown-chamfers-region-is-not-kept`).

## Done when

The witness refuses at 9 mm, saying that the band meets itself and at what
setback, and is told as one that exists at 7 mm. A search in `f64` found the
same between two cylinders with a ball's side inside one and outside the
other, and between a plane and a ring torus, so it is no matter of these two
supports.
