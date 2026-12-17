---
id: the-plane-torus-square-read-at-the-band-edge-stops-at-the-sections-coincidence
kind: issue
title: Plane × torus on the section value: a face read square to the torus's axis off its centre stops at the section's coincidence, read moot, not at the section end; held red
status: closed
opened: 2026-12-17
priority: P1
cost: M
refs: [conic-pairs-on-the-value-moved-two-band-edge-refusals-and-boss-unions-section, the-plane-torus-conic-pairs-on-the-section-value]
closed: 2026-12-17
pr: 9507
---

## Closed (2026-12-17, PR 9507)

PR 9526 typed a site's gap read in band off a stood-in circle as the
join's square-to-axis section end, on the plane's face
(`carried_site_refusal`, listed by `stood_in_circle_plane`). PR 9507
adds the plane × torus pose read square to that list: the section's
concentric circles (`PlaneTorusSection::ConcentricCircles`) are the
torus's stood-in circles. The six off-centre reads now refuse as
`JoinError::SectionEndEscalated { reading: SquareToAxis }` with their
question and lever, in both orders and every op, at the default ε,
1e-6 and 1e-12, so the row runs unpinned. The stood-in circle rows
carry the torus pose (`a_gap_in_band_of_a_torus_concentric_circle_names_the_plane`),
which a list without the torus arm turns red.

Found by the U2 lane (`sectcone/plane-torus-on-the-value`, PR 9507),
which moves every plane × torus pose onto the section value and the
carried lane. This is the torus counterpart of the cylinder rows that
PR 7354 moved
(`conic-pairs-on-the-value-moved-two-band-edge-refusals-and-boss-unions-section`).

**The row.** `sweep::all section_end_poses::a_torus_section_read_square_off_its_centre_refuses_as_the_inputs`
(split out of `a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
in the PR's fix pass, so the pin covers these six reads alone).
The ring torus `R = 2`, `r = 0.5` about `y` meets a block whose face
`y = h` is turned `ε/(R + r)` about `z`. Off the torus's centre
(`h = 0.2`), the row used to refuse at the join as
`JoinError::SectionEndEscalated { reading: SquareToAxis }`, with its
question and lever. In both orders and every op (∪, ∩, ∖) it now stops
earlier:

`Escalated { decision: Coincidence(Section, Moot) }`, predicate
`curve_carrier_gap`, at margin `1.0728716e-9`, `1.0728719e-6` and
`1.0728784e-12` at the default ε, 1e-6 and 1e-12.

The closed form reads the face square, so the section value lists the
concentric circles. The carried lane seats the germ's site on them
(`CarriedSection::site`), and the real face's section lies about
`1.07 ε` off them. That is in band, so the gap reads moot and
escalates. The refusal now carries no section-end reading and no
lever. The row's other halves still hold: `h = 0` (homing reads the
rim's stand-off first), the face moved square, and the clearly tilted
face's lever.

Measured on hosted CI: base `7a535d6ba` passes at all three ε (run
50002951441, default ε). The head fails at the default ε (run
49998082628), at 1e-6 (run 50007368196) and at 1e-12 (run
50005371475).

**Held:** the row runs under `test_utils::pinned_red::row` at every ε,
naming the six lines with their margins. It reads nothing else, so a
seventh line or a changed one turns the pin red. The halves that hold
(`h = 0`, the face moved square, the lever) run unpinned in
`a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
and `the_torus_square_lever_off_its_centre_builds_at_its_volumes`.

**The question** is the same one the 7354 row asks of the cylinder.
When a face is read square at the band edge, should the carried lane
answer with the section end's square reading and its lever, or is the
section's moot coincidence the right refusal? Whichever way the 7354
row is judged decides this row too.
