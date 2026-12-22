---
id: an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval
kind: issue
title: At Interval a cylinder section held on its arc carries its principal frame's enclosure into its anchor and the parameters read from it
status: open
opened: 2026-12-13
priority: P2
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

## Where the hold engages, the step divides by the tilt

The frame's enclosure is not the only width. `tilted_section_anchor`
reads `ξ` at the pivot's own scale with no division by the tilt, but
where `ξ` is held to `±(1 − |c|/2)` the anchor steps along its ruling to
the plane by `r·(ŵ·n)·(ξ − cos θ₀)/c`, which divides by `c`. At
`Interval` that step carries `ξ`'s whole width scaled by `1/|c|`, so the
held anchor's box runs `r·w_ξ/|c|` along the axis (both reviews of PR
9159, r1 n2 and r2 MINOR-2; r2's `cyl.rs`, r = 1, `ξ` beside ±1):
`1e-14` wide unheld, held `5e-12` at `c = 1e-3`, `4.7e-10` at
`c = 1e-5`, `4.5e-8` at `c = 1e-7`, and with the pivot past the section
(`ξ = 1.3`, `−2`) at `c = 1e-7`, `1.0e-2` and `3.3e-2` m. The phase is
then `6e-7` wide at a tilt of `1e-5` against `2e-9` unheld (r1). The
enclosures are sound (no midpoint off a surface past its width), and the
base's far centre was comparably wide (`u·r/c²`, by estimate); it is a
cost of the `Interval` lane, which the f64 lane does not pay.

## Two verdicts it moves at 1e-12 (2026-12-14, PR 9159 triage)

Two slow rows certify on the PR's base and escalate on its head. Both are
`sweep::split_section_rings` at ε 1e-12:
- `a_block_through_a_seam_corners_section_face_beside_its_arc_reads_its_crossing`;
- `a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose`,
  at `Interval`.

Each fails at the same place: `Join(Euler(DescriptionUncertified { Minted,
Escalated { EndpointEnd, sample 8, carrier_endpoint_end } }))`. The minted
section edge's end-pin distance encloses `[0, 1.1102627e-12]`, which is 11%
past ε. The read parameter's width (about `4e-13`, above) times the
section's speed accounts for it. That makes it a loss of the `Interval`
lane, sound and terminal, where the truth is on the pin. The rows stay red
until this item narrows the parameter.

**Witnesses, pinned (PR 9159).** The two rows above pin this refusal at ε
1e-12 at `Interval` (`split_section_rings::the_anchors_interval_loss`),
and red if the split builds there. Un-pin them when this item lands.
