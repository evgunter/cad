---
id: a-walls-ray-stops-at-the-top-caps-turn-past-three-tenths
kind: issue
title: A wall's ray stops at the top cap's turn past three tenths: each atan2 of the turn reads a slope bounded over a hull that nears the origin
status: open
opened: 2026-12-20
priority: P2
cost: M
---

Filed by BOXFINISH's form-remainder-bound lane (branch
`boxfinish/form-remainder-bound`), closing
`a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide`.

**What stops it.** With the first-order form's remainder bound
(`sym::read`'s `make`), every wall's own ray reads `Out` through
`± 0.25` on the extrude door's slab and on `topo`'s `lined_brick`. At
`± 0.3` each stops at `side_at_infinity_winding`, the top cap's turn
about the crossing (`solid_contain::turned_inside`, the margin
`(|turn| − π)·arm`), enclosure `[−5.08, 4.21]`. The value is invalid
(`[−5.39, 16.17]`, not certified); the door reads it under
`Domain::Checked`, finds every operation defined, and the margin
straddles, so it is undecided.

**Not READREACH's `an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`.**
That row asks what E12 makes of such an answer. This one is the
enclosure's width: traced through the `checked` memo (a scratch probe
printing each node of the walk), a walk under `Domain::Held` reads the
same `[−5.08, 4.21]` to the last digit, so the domain rule costs
nothing here.

**Where the width is.** The turn sums one `atan2(cross, dot)` per edge
(`solid_contain::loop_turn`). The crossing point is wide, so the
`atan2`'s arguments are (`cross` in `[−5.59, −0.10]`, `dot` in
`[−0.43, 15.94]`). `sym::read`'s `Atan2` arm linearises about the
centre with the slope `x/(x² + y²)` enclosed over the hull of the
arguments' ranges, where `x² + y²` nears zero: one term reads
`k = 279`, `r = 280` against an image `[−2.91, −0.006]`; another
`k = −32`, `r = 33`. Their sum keeps those coefficients (the
range's band cannot help, since `Σ|k|` alone exceeds the range), and its
`abs` straddles (`[−5.75, 4.37]`), so `|turn| − π` reads `[−π, 2.6]`.
Every member's crossing lies outside the cap, where the turn is `0`.

**What might lift it.** A linearisation that falls back to the image
where the slope bound is wider than the image over the range (a form
with no linear part, remainder the image's half-width), chosen in
`make` beside the meet of the two remainder bands; or an `atan2` slope bounded over the
range only. Measure on the remeasure rows (`sweep`
`remeasure_after_the_doors::remeasure_door_slab_each_aim_per_face`,
`topo` `side_reader::boxed_brick_rows::tilted_cap_rows::remeasure::remeasure_each_aim_per_face`, both
`#[ignore]`d). Past it, at `± 0.45`, the edge gap is the next stop
(`the-read-doors-exact-method-reads-the-plain-form-where-a-selects-atoms-have-no-enclosure`).
