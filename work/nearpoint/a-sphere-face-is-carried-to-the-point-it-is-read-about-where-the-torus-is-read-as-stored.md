---
id: a-sphere-face-is-carried-to-the-point-it-is-read-about-where-the-torus-is-read-as-stored
kind: issue
title: A sphere face is carried to the point its flux is read about, where a torus face is read there with its record as stored
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## What

`topo` reads a shell's faces about one of its vertices, and there are two
ways to do it for a curved face:

- **Read as stored.** `geom_brep::props::curved_face_about`
  (`crates/geom-brep/src/props/curved.rs:2731`) takes the record as it is
  and the point `about`. The cylinder, the torus and the spindle use it.
- **Carried.** `carried_closed_form` (`crates/topo/src/props.rs:6416`)
  moves the surface and the loops by `−about` and reads the flux about the
  origin. The sphere and the cone use it.

The carried centre rounds at its own distance from `about`, a radius off,
which the sphere's standing `d` off its record cannot take. So the sphere
has a way round the carry: `topo` reads `d` before it (`sphere_offset`,
`curved.rs:4962`) and hands it to `sphere_face_at_offset`
(`curved.rs:2608`).

A sphere face's flux about `about` is `(a − about)·A⃗ + S(a)`, and `S(a)`,
`A⃗` and the area read the record alone. So `sphere_face` can take `about`
as `torus_face` does, and read the record as stored.

## What it costs today

One entry point and one optional argument that exist only for the carry,
and two readings of `d`. The face's shape term takes the stored one;
`loop_areas` (`curved.rs:5121`) takes each loop's from the carried centre,
which moves an area by no more than the carry's rounding times the area
over the radius. No wrong reading is known.

## Done when

`curved_face_about` answers for a sphere, `sphere_face_at_offset` and the
`sphere_offset` argument of `curved_face_read` are gone, and
`carried_closed_form` has no arm for the sphere. The rows of
`geom-brep/tests/a_sphere_face_reads_no_datum_at_a_lever.rs` and
`sweep/tests/a_thin_cap_keeps_its_digits.rs` hold their guards.

The cone is not in this row: whether its carry costs anything was not
looked at.

Found when PR 10193 (sphere) met PR 10189 (torus) on main; PR 10382 has
since moved the cylinder.
