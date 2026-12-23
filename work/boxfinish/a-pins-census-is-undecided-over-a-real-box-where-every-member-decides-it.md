---
id: a-pins-census-is-undecided-over-a-real-box-where-every-member-decides-it
kind: unit
title: A round pin's finish is undecided over a real box on its radius, height or turn: its rim is read as an ellipse at the drive's scalar, and an edge's crossing with a plane is measured by subtracting its two ends
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/a-turned-pins-census-over-a-real-box
refs: [delete-the-box-scalar-sweep-leaf-switch, a-conics-root-is-read-back-against-its-plane-so-an-end-run-is-undecided-over-a-box, a-pin-whose-seam-lies-in-a-cubes-face-plane-is-undecided-over-a-box-on-its-radius]
---


Found by the deletion of the box-scalar leaf switch: the editor-core row
`gap_reads_a_cell_against_a_round_face::the_analysis_lanes_read_a_round_gap_over_its_radius`
certifies on main without asking the assembly's census, and refuses once
the gate runs at the body's own node.

Measured on a scratch merge of `boxfinish/delete-sweep-leaf-switch`
(`176ddba485`) with main (`05b661ad1c`), ε 1e-9, `Sym<Interval>`; a pin
of radius 0.5 and height 2, turned an eighth of a turn about
`(1, 0.3, 0.2)`, beside a unit cube one of whose edges crosses it.

## Cause 1: a circle is not round at the drive's scalar

`Statement::round` (`crates/geom/src/curves/conic/locus.rs`) asks whether
a conic's two semi-axes are one value through `Real::same_value`, the
switch that lets a certificate be read by its support. `Sym` answers it
`false` always, for a value against itself too. So two circles are
compared by `round_gap` at `f64` and at `Interval`, and by the ellipse
arm `frame_gap` at every `Sym`. `round_gap` cancels exactly (`r₁ − r₂`
and `n̂₁ − n̂₂` have the zero form); `frame_gap` divides by `h` and by
`|up|`, whose remainders are second order in the box and share nothing.

`curve_pair_pose_one_curve` over the two half circles of one rim: true
value the rounding charge, 1.8e-15; read `[1.8e-15, 3.3e-6]` at ± 1e-4.
It is the ONLY reading that refuses the test row's document, whose box is
the radius alone, for the pin and for the bore. It needs no cube and no
turn: a lone upright pin's `⊔` gate shows it on main in 0.2 s.

## Cause 2: a crossing's length is taken back out of its two ends

`pierce_span` (`crates/topo/src/census.rs`) places an edge's crossing
with a plane at `t ± reach`, `t = r₀/(r₀ − r₁)`, and stores the two ends.
`pierce_inside`, `span_clear_as` and `span_reach` then subtract them, and
`Span::extent` and `projected_overlap` subtract them again through the
`Stretch`. The true difference is `2·reach`, a rounding. The quotient's
second-order remainder is counted once for each end, so it does not
cancel: `pm_census_ef_pierce_span`, `ef_pierce_height`, `ee_parallel`
(levered at that length) and `ee_overlap` all read it.

It shows where the edge's height or its turn is in the box, never with
the radius or a slide alone. The 48 such readings the deletion's lane
counted come from a harness that boxes every number in the document, the
placement's included; the test row does not ask them undecided.

## Prototype

A circle round by its kind, and the span holding its width: the pin and
the bore certify in one leaf at ± 1e-4 and at ± 1e-3 on the radius, and
the pin does with all 22 of its numbers in the box.

## Not this row

- `a-conics-root-is-read-back-against-its-plane-so-an-end-run-is-undecided-over-a-box`:
  the same pin turned about x.
- `a-pin-whose-seam-lies-in-a-cubes-face-plane-is-undecided-over-a-box-on-its-radius`.
- An ellipse whose two semi-axes are equal is still read by `frame_gap`
  at `Sym`.
