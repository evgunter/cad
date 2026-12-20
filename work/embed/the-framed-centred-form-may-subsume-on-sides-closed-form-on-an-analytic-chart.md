---
id: the-framed-centred-form-may-subsume-on-sides-closed-form-on-an-analytic-chart
kind: issue
title: On an analytic chart the centred form, read in the carrier's frame, now reads a plane through a torus meridian side as zero, which on_side's closed form was written to do: whether on_side's iso-circle reading is still needed there is unread
status: open
opened: 2026-12-20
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
dropped. The row still pins `on_side`.

Not read: whether `on_side`'s closed form decides anything on an
analytic chart that `centred` now does not, at other kinds or wider
sides. If it does not, one of the two readings can go. A spline chart
still reads `centred` in world coordinates, so `on_side` may stay there.
