---
id: the-within-band-readers-quadric-closed-forms-are-kept-by-their-carriers-net-width
kind: issue
title: The within-band reader's sphere and plane closed forms are kept by rows where limb 2 stops at the carrier net's own width
status: open
opened: 2026-12-06
priority: P3
cost: M
refs: [the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding]
---

Filed by `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`
(branch `shell/torus-core-composite`), which retired the reader's torus
closed forms (the coaxial constant and the meridian deviation) once the
torus composite stopped reading at `u·R²/r`.

The reader's first stage (`crates/geom-brep/src/within_band.rs`
`closed_form_lies`) still keeps the first-harmonic constant of a conic
against a quadric and a conic's offset from a parallel plane, because at
`ε` 1e-12 limb 2's enclosure alone refuses on these lying carriers
(`within_band::rows::the_closed_forms_answer_where_the_enclosure_alone_refuses`),
measured at `f64`, bound `b` against the net's width `w`:

| carrier | placement | b (m) | w (m) |
|---|---|---|---|
| tilted great circle on a 200 m sphere | origin; (700, 700, −700) | 1.02e-12 | 1.39e-12 |
| small circle on a 450 m sphere | (3000, −3000, 3000) | 1.29e-12 | 2.05e-12 |
| tilted great circle on a 450 m sphere | (3000, −3000, 3000) | 2.20e-12 | 2.73e-12 |
| a 450 m circle in a plane (`Interval` only) | (3000, −3000, 3000) | 1.04e-12 (stall) | — |

Each bound is below its width: the composite is not the limit, the
carrier's certified net is (its width on a 200 m circle at the origin is
about 60 `u·R`). The same holds for one torus carrier no closed form
reads any more, the meridian of the ring (450, 135) at (3000, −3000,
3000): b 2.27e-12 against w 3.41e-12, so the reader refuses it at 1e-12
at both scalars, as it did before the retirement (the meridian closed
form did not read it either). And `crates/sweep/tests/session_box_reach.rs`
`a_bar_cutting_a_large_torus_inside_the_box_builds` (a torus R 700,
r 50 about (0, 300, 0), cut by a bar) still refuses its spiric section
at 1e-12 on limb 2: b 2.57e-12 against w 3.87e-12 over 113 m.

Wanted: a net whose width on a circle of a few hundred metres sits
within the finest band, after which the remaining closed forms retire
as the torus's did; or a finding that this width is the floor at that
scale, in which case these rows are the closed forms' standing reason.
