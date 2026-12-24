---
id: the-grooves-end-wall-lies-on-both-sides-of-the-pyramids-faces-at-1e-12
kind: issue
title: At 1e-12 the groove's end wall, a micron across, is refused against each of the lying pyramid's two faces: neither face lies on one side of the other's plane
status: open
opened: 2026-12-24
priority: P2
---


## Finding

Holds, at ε = 1e-12, topo's
`a_vertex_read_by_two_sector_passes::a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`
on the at-rest gate (`fa3f767035`, PRs 10399 and 10464 in). The body is the union
`x ∪ y` of the partner inside the lying pyramid, the pyramid 100ε off the top, at
rest. It is built as valid; not checked on its own.

Two pairs, mirror images, each `Uncertified`, `Departure`:

- `6v1`/`12v1` across `13v1`;
- `6v1`/`15v1` across `16v1`.

`6v1` is the groove's end wall, about 1.4e-6 m across, and each shared edge is one
of its sides. Off the pyramid face's plane, its two corners that are not on the
shared edge stand 1.58e-11 m on one side and 6.8e-10 m on the other. The pyramid
face's corners stand 0.3 m on one side of the wall's plane and 0.2 m on the other.

So neither face lies on one side of the other's plane, and
`injective.rs`'s `flat_walls_part`, which needs one that does, declines. What the
cells' own reading lacks was not traced.

They were met by passing over the refused pair before each, so this is not all that
may stand in the way: see
`a-plane-cell-at-a-notchs-end-holding-a-convex-corner-and-its-short-edges-reflex-far-corner-is-read-by-no-presentation`
and `two-plane-faces-at-the-lying-pyramids-apex-alone-are-refused-at-1e-12`.
