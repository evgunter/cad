---
id: the-framed-centred-form-may-subsume-on-sides-closed-form-on-an-analytic-chart
kind: issue
title: On an analytic chart the centred form, read in the carrier's frame, now reads a plane through a torus meridian side as zero, which on_side's closed form was written to do: whether on_side's iso-circle reading is still needed there is unread
status: open
opened: 2026-12-20
priority: P4
cost: E
---


## Finding (embed/flat-cone-routed, 2026-12-20)

`injective::presentation_rows::a_side_on_a_meridian_reads_a_plane_through_it_off_its_closed_form`
(`crates/topo/src/injective.rs`) asserted a contrast. `on_side`
(through `iso_circle`) reads a plane through a torus's meridian `u = 0.7`
as zero along a quarter-turn side, while `centred` read it as nonzero,
its error being the length squared. Since `rates_on` reads a linear
separator's partials in the carrier's frame
(`geom::Surface::jet_along`), `centred` reads that side as
`±2.9e-15`, which is zero at the band. The contrast assertion was
dropped, and with it the row's pin of `on_side`'s closed form: with
the closed form off, the row is green. It is renamed
`a_side_on_a_meridian_reads_a_plane_through_it_as_zero`, what it now
pins.

## Measured (fix pass, 2026-12-20)

The closed form switched off in `on_side` (its `iso_circle` arm), the
topo fast set (5445 rows) reddens three:

- `posed_rows::a_cone_crossing_a_posed_sphere_face_past_its_circle_is_not_certified`;
- `posed_rows::a_sphere_face_beside_a_circle_its_row_reads_by_enclosure_is_read_in_its_pose`;
- `tied_rows::a_cylinder_tangent_to_a_torus_along_its_equator_is_read_apart_at_second_order`.

Each reads a side on a circle against a curved separator (the cone
strip's carrier; a torus's carrier). There `centred` reads `Psi::rate`
over the image's box. Without the closed form the posed rows split at a
departure on cells short of the crossing, where they certified, and the
torus row's tangent cylinder is not read apart. So
the closed form is not subsumed, and the two are not two
implementations of one logic: the framed centred form reads a linear
`ψ` only.

What is left is cleanup, hence P4: whether the closed form's arm under
a linear `ψ` on an analytic chart decides anything the framed centred
form does not. If not, that arm could defer to `centred`. Not measured
per kind or width.
