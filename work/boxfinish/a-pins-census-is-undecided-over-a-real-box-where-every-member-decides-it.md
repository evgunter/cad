---
id: a-pins-census-is-undecided-over-a-real-box-where-every-member-decides-it
kind: unit
title: A round pin's finish is undecided over a real box on its radius, height or turn: its rim is read as an ellipse at the drive's scalar, and an edge's crossing with a plane is measured by subtracting its two ends
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/a-turned-pins-census-over-a-real-box
refs: [delete-the-box-scalar-sweep-leaf-switch, an-ellipse-of-equal-semi-axes-is-round-at-f64-and-not-at-the-symbolic-scalar]
pr: 9898
closed: 2026-12-23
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

## Built

A circle is round by its kind; the crossing's placement holds its middle
and half-width, and a span its start and length, and each derives its
ends. On a merge with the deletion the test row above passes in its
16-leaf budget, pin and bore.

- An overlap that is the whole of the first span reads that span's own
  length.
- A cone's apex holds how far a root can lie from it as one width, not
  as two ends (`Singular`, `crates/geom-brep/src/curve_face/pose.rs`).
- A span's extent is read on its direction through the origin, so no
  place cancels out of it.

## Not this row

- The same pin turned about x is undecided on `curve_face_end_run_at`:
  `a-runs-end-rule-reads-its-roots-height-before-its-end-so-a-root-decided-nowhere-escalates`
  (`boxfinish/a-tubes-end-run-over-a-box`).
- A pin whose seam lies in a cube face's plane is undecided on
  `curve_carrier_gap`: `a-closed-foots-zero-reach-enters-its-gap-as-an-unknown`
  (`boxfinish/an-on-carrier-gap-over-a-box`).
- `an-ellipse-of-equal-semi-axes-is-round-at-f64-and-not-at-the-symbolic-scalar`.
- `Crossings::reach` (`crates/topo/src/ray_walk.rs`) takes a reach back
  out of `at ± r`; the solid-rays lane has it.

## Closed

By PR 9898, as "Built" says. The pin and the bore of the test row certify
on a merge with the deletion of the leaf switch, and `sweep`
`a_pins_gate_decides_over_a_box` holds the gate to it on main. Deciding a
rim's halves one curve costs a turned pin's gate seconds:
`two-arcs-of-one-circle-find-their-shared-run-through-each-others-feet`.
