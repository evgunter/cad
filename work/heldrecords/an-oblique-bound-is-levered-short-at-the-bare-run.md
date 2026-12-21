---
id: an-oblique-bound-is-levered-short-at-the-bare-run
kind: issue
title: An oblique sector bound is levered at the bare run off the locus, short of the run/|sin θ| both faces hold along it
status: open
opened: 2026-12-20
---


Found by the delta review of PR 9565 (`heldrecords/tangent-lump-shared-run`,
m1 and the style note on the lean, 2026-12-20). The probe is
`review_probe_an_oblique_bound_is_levered_short_at_the_bare_run` on
`heldrecords/review-zero-run-delta-probes` (04b1fb207).

## What

PR 9565 levers a sector bound's second order at its own side's run off
the locus (`sectors::tangent_relative_side`, `SecondArm::Sides`). It
levers at the bare run, whatever the bound's angle θ to the locus. The
relative curvature along the bound is κ_rel·sin²θ, so it reads
κ_rel·sin²θ·run²/2. The region both faces hold reaches run/|sin θ| along
the bound, where the sagitta is κ_rel·run²/2: the value the glue door
certified across the locus.

The bare arm is short by 1/|sin θ|. An oblique bound can therefore read
in band, and refuse `Coincidence(TangentSide)`, at a pose the door glued
with its sagitta across the locus definite. The probe shows it: the
near-equal bore, the wall ±0.5, the bore's sheet ±s, with δ·s²/2 a
hundred bands. Across the ruling the side reads; at θ with δ·sin²θ·s²/2
at the band's middle, it escalates. No whole-operation pose has been
built.

**A stand-in of the same class.** The lean that picks the bound's side
(`bool_tangent_bound_side_of_locus`, `Margin::levered(d̂·across,
reach)`) is decided at the bound's own reach. That is a refusal source
no row exercises: a bound nearly along the locus refuses in band there.

## Owed

Lever each bound's direction at the per-bound arm, min(the own face's
first exit along d, the other face's first exit along d), as tier 3′
now states ("A reading of one direction off the locus is levered at how
far both faces run that way"). The same arm decides the lean. This is
the remedy the rows
`a-touch-at-a-point-of-the-locus-levers-its-sector-readings-at-a-bounds-own-reach`
and `a-tangency-the-door-keeps-no-locus-for-levers-its-sector-readings-at-a-bounds-own-reach`
name.
