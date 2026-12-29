---
id: a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude
kind: issue
title: The rotational lane's junction closure charges a harmonic end's enclosure width times its channel's amplitude, so steep plane sections of a cylinder escalate props_chart_junction_closed at 1e-12 with their points agreeing
status: open
opened: 2026-12-12
priority: P2
cost: M
---


Filed by TESSLIE (lane `tesslie/prism-corner-eps`, PR 8835) from that PR's
measurement and its reviewer R1's.

## What

The rotational lane reads each junction's two chart ends as enclosures
(`chart_end`, `crates/geom-brep/src/props/quad/rotational.rs`) and
hands their difference to `interval_loop_turns`
(`crates/geom-brep/src/props/closure.rs`). The closed decision
(`props_chart_junction_closed`) takes the gap's **upper** bound, so the
two ends' enclosure widths are charged as gap. A harmonic edge's height
channel `v = c0 + ca·cos t + cb·sin t` on a steep plane section of a
cylinder has amplitude `A ≈ R/tan θ` (`θ` the plane's tilt off the
axis), and its end reads about `A` times the trig enclosure's width plus
a few ulps of `A`. Once that passes `3ε`, the junction escalates in band
even though its points agree: the gap's lower bound is at rounding.

## Measured (ε = 1e-12)

- `crates/sweep/tests/a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta.rs`
  had `A = 90.7`. With `trig_at`'s old double-angle enclosure (1.2e-13
  at `t ≈ 2.38`) its `Δv` was `[−5.8e-12, 5.6e-12]`, gap lower bound
  1.3e-15, and it escalated at margin 2.8e-12. PR 8835 narrowed the trig
  (under about 5.4e-15 over a period), so it now passes. That is a fix
  of the trig's width, not of this class.
- `crates/sweep/tests/section_end_poses.rs` `JUNCTION_IN_BAND`,
  poses `(0.7, 3, 3e-4, 0.3)` and `(0.95, 3, 3e-4, 0.5)`, have
  `A = 1/θ ≈ 3333`: `v = 2333.6 − 3333.3·sin t` meets the rim `v = 1`,
  and `v = 3167.2 − 3333.3·cos t` meets `v = 0`. Their `Δv` is
  `[−4.5e-12, 3.2e-12]` and `[−3.6e-12, 4.1e-12]`, straddling 0, and
  they escalate `props_chart_junction_closed` at 1.5475e-12 and 1.0934e-12. Here
  the width is mostly ulps of the 3e3-sized terms, not trig. Before PR
  8835, the wider trig put the high excess past `Kε`, so they read
  `props_chart_junction_open` at margin 0. Both are pinned there.
  Since PR 10032 (the trig series summed in Horner form, a small offset's
  `cos` read a few ulps wide where it read about 19), both build at 1e-12,
  and both parts' volumes hold the closed form to `1e-14` or better. The
  table is now `BUILT_AT_THE_FINE_BAND`, and the row checks those
  volumes (GREEN, lane A, from
  `work/tesslane/main-red-two-section-end-poses-close-their-junction-at-1e-12-since-10032.md`).
  Like PR 8835, this is a fix of the trig's width, not of this class.
- `crates/sweep/tests/split_seam_vanishing_tilt.rs`, the `ψ = 1e-3`
  poses (`A ≈ 1000`), refuse at the at-rest gate with
  `props_chart_junction_closed` (R1's reading; that file's doc names the
  mechanism: the ellipse's chart image at the vertex is read through its
  centre, `1/sin ψ` away).
- `crates/sweep/tests/bisector_nodes.rs`, the 3° slanted bores: every
  cell refused `props_chart_junction_closed` at 1e-12 (base margin
  3.707e-12). With PR 8835's narrower trig the worst gap is 6.9e-14 and
  every cell builds (R2's measurement). The narrower trig fixed this
  one, as it did the prism corner; neither is a fix of the class.
- Likely the same: `work/measuredoor/a-wall-grazing-a-plane-face-leaves-its-volume-uncomputable-at-1e-12.md`
  (closed), a wall grazing a plane face at 0.14°, which escalated
  `props_chart_junction_open` at margin 0, the shape the section poses
  had before PR 8835. It builds at 1e-12 since that PR, by the narrower
  trig again.

## How close the live instance sits

At PR 8835's head (before PR 10032 let them build), the section-end
poses read a gap of
`[2.2e-16, 4.55e-12]` against a slack of 3.0e-12: 1.52× the slack, and
all of it width. A junction between two harmonic edges adds both ends'
widths, so the trig term alone (`A·6e-15` an end) reaches the 3ε slack
at `A ≈ 300` at ε = 1e-12. Before ulps of `A` are counted, that is a
tilt of about `R/300` off a cylinder's axis.

## What it blocks

Every listed body is a loud refusal at 1e-12 (`VolumeUncomputable` or
`ResultNotAtRest`), not a wrong body, and each passes at the default ε.
A steep section of a cylinder (tilt of a few degrees or less) does not
finish at the tightest ε. Hence P2.

## Way through (not decided)

Read the end's height where it is not a cancellation, for example off
the vertex or off the other edge's channel at the junction. Or state the
end's width as a term of the junction's slack, the way `end_slack`
already states the pcurve envelope and the parameter bracket, as a
bound the closure is owed rather than as gap. Which is right is a
design question for this program.

