---
id: two-arcs-proved-one-circle-refuse-on-their-witness-over-a-wide-box
kind: issue
title: two arcs of one circle proved one curve still refuse over a wide box: the pair reader measures its witness against the carrier by an enclosure
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`geom_brep::curve_pair::meet` proves two arcs of one circle to be one curve
where their carriers are the same expressions (`one_curve_gap`,
`crates/geom-brep/src/curve_pair/pose.rs`). It then reads its witnesses, each
a point of the one arc, against the other as it reads any point
(`Span::contact`, `crates/geom-brep/src/curve_pair/span.rs`). Over a box wider
than the band that reading escalates (`CarrierRead::Gap`), though the proof
already puts the witness on the other carrier. All that is left to ask is where
on the span it lies.

**Measured** at ε 1e-9 on the disc's slab of
`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`
(`each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`), radius
0.05 ± 1e-6: the two halves of a cap's rim refuse at a gap enclosed in
`[0, 2.0e-6]`. Two like arcs whose spans end at `Real::pi` decide
(`two_halves_of_one_circle_are_one_curve_over_a_wide_box`,
`crates/geom-brep/src/curve_pair/one_curve_rows.rs`), so what is lost may be in
how the slab states its spans. That was not traced.

**What it costs.** No body is known to be refused for it. Tier 3's
self-meeting arm sets the refusal aside, since the two arcs are shown apart
past their shared ends (PR 10556). The census reads the same pairs through
`meet`, and whether a finish over a box stops there was not looked at.

**What would close it.** Carry the proof with the coincident pose, and read a
witness of it for its place on the other span alone.
