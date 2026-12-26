---
id: a-cone-faces-nappe-is-the-edge-middles-so-an-edge-on-the-other-one-certifies
kind: issue
title: Limb 2 takes a cone face's nappe from the middle of the edge it reads, so an edge wholly on the other nappe certifies
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of ONEROUND's nappe unit (its n-2), by reading. No body
was built.

`crates/geom-brep/src/pcurve_cache/projected.rs`, `face_locus`, names the
nappe that limb 2 reads a cone face's edge against by the height of the
edge's own middle. The face is not asked: the edge's door is handed two
surfaces, and a cone surface is both nappes. So:

- an edge wholly on the other nappe is read against that one, and
  certifies as an edge of the face;
- an edge that runs through the apex with its middle past it is held to the
  other nappe, and is refused for the half that lies on the face.

`work/pcert/an-on-chart-net-through-a-double-cones-apex-ends-in-the-lever.md`
names the same choice for a net on the double cone, and
`work/honeone/cone-nappe-is-decided-in-five-places.md` is the wider class,
which nappe a face lies on being decided in several places.

**What would close it:** the edge's door is told the face's nappe, or a
decision at the face that every one of its edges lies on one nappe, with a
row for each of the two cases.

## Read 2026-12-26 (nothing run)

Still so. `Limb2Net::of` (`geom-brep/src/pcurve_cache.rs`) hands
`face_locus` the height of `carrier.mid_point(window.0, window.1)` and
`face_locus` returns `Locus::Nappe` from that alone. Neither takes a face
or a nappe. The touch's shared partition builds both its operands' nets
with `Limb2Locus::Face`, so it takes the nappe the same way. The enum
already is the switch between the face's reading and the carrier's, so a
nappe told by the caller would likely enter as data on
`Limb2Locus::Face`.
