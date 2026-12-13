---
id: an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval
kind: issue
title: At Interval a cylinder section held on its arc carries its principal frame's enclosure into its anchor and the parameters read from it
status: open
opened: 2026-12-13
---


Filed by `conic/anchor` (PR 9159), which mints `plane_cylinder_section`'s
tilted ellipse held on its arc (`intersect.rs`, `tilted_section_anchor`).

At `Interval` the anchor `f + r·(cos θ₀·ŵ + sin θ₀·v̂)` is formed from
the minted principal frame (`ŵ`, `v̂` from `tilted_section_major`, about
`3e-15` wide on a unit fixture), so the anchor is about `1e-14` wide
where the centre-held section's centre, `o + a·t*`, read no frame. The
parameters the join reads off it (`SectionConic::param`, the conic's
azimuth turned by the anchor's anomaly) come out about `4e-13` wide.

Measured on `split_section_rings::plane_section_areas_enclose_the_closed_form_at_interval`
(`crates/sweep/tests/split_section_rings.rs`): the outline's area
enclosure is `1.3e-12` wide against `1.7e-13` on the base. The
enclosure still holds the closed form. That PR moves the row's bar from
`1e-12` to `4e-12`.

Not measured: which step widens the parameters tenfold past the
anchor's own width (the turned azimuth's pair at `Interval`, the join's
period arithmetic, or `Azimuth::near`'s own enclosure), and whether an
anchor formed without the frame (on the ruling through the pivot, its
across-axis offset read from the wall's own frame) narrows it.
