---
id: a-bands-edge-on-a-cone-or-a-torus-has-no-certificate
kind: issue
title: The edge where a fitted band meets a cone or a torus is not certified from the band's description
status: closed
priority: P1
cost: M
opened: 2026-12-28
closed: 2026-12-28
pr: 12083
branch: canal/band-edge-kinds
refs: [a-blend-against-a-cone-or-a-torus-is-not-fitted, a-mugs-handle-cannot-be-filleted-where-it-meets-the-cup]
---

The band itself is fitted and certified beside a cone and a ring torus. The
edge along which it meets one is not: `DescribedContact::serves`
(`crates/geom-brep/src/described_contact.rs`) takes a plane, a cylinder or
a sphere, and `certify.rs` refuses any other as
`RowRefusal::UnservedSupport`. So a mug's handle cannot be carved with a
fillet until this is served too.

The three kinds are the ones that bend the same at every point.
`DescribedContact::parts` decides that the ball and the support part at
second order over the whole edge from
`min_radius_of_curvature_toward(support, p, toward)` at the first station
alone. On a ring torus that bound is global (`r` inside, `R − r` outside),
so the reading holds as it stands. Outside a cone there is no bend. Inside
one the radius is the distance from the axis, which changes along the edge,
so it has to be bounded over the edge: the band's own certificate has that
distance in every cell (`blend_fit/support.rs`, `Level::off_axis`), and
does not keep it.

`crates/geom-brep/tests/a_bands_contact_is_read_from_its_description.rs`
holds today's refusal.

## Closed

`DescribedContact` serves both kinds. No certificate keeps anything more than it
did.

- **Inside a cone** the least radius is bounded over the whole edge, from the
  edge's own carrier and the cone's axis (`curvature_arm::arms_along`).
- **Outside a ring** the text above takes the bound `R − r`, which holds
  everywhere. That refuses a ball larger than the hole wherever it stands. So the
  ring's bend is bounded along the edge as well, from the edge's least distance
  from the axis, and `R − r` is only its floor.
- **A chamfer's edge** was read as a crossing on the description's word, on every
  kind of support. It is now proved to turn one way over the whole edge, or
  undecided. Two rows hold what is left:
  `a-chamfers-edge-that-turns-from-ridge-to-valley-stands-in-silence` and
  `a-chamfers-edge-that-turns-one-way-is-not-always-proved`.
