---
id: a-joint-replaces-an-images-end-with-no-bound-on-how-far-the-end-stood-off-it
kind: issue
title: A joint replaces an image's end with no bound on how far the end stood off it: chart_region's polygon takes the lift's joint for every image on a coordinate line, and no reader checks the image's own end against it
status: open
opened: 2026-12-06
priority: P3
cost: E
---


Found by EMBED's unit
`the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole`
(branch `embed/harmonic-corner`, PR 8633), from a probe its reviewers
read.

## Finding

`topo::chart_region::pcurve_entry` (`crates/topo/src/chart_region.rs`)
takes as an image's entry the joint the loop's lift reads there
(`Lift::joint_point`: the meet of two held values where a row meets a
column) for every image on a coordinate line, iso or harmonic. The
image's own end is not compared with it: the joint replaces it, and
neither `pcurve_entry` nor the lift bounds how far the end stood off.
`pcurve_entry`'s doc says so.

## Measured

A probe in `pcurve_entry` (the joint against the harmonic arm's own
value at the image's end), over the topo, sweep, mesh and editor-core
fast sets at the default ε (1e-9) and the topo and sweep reader rows at
1e-6 and 1e-12: 3348 vertices of built bodies in 34 tests, 746 moved.
All but one moved by at most 3.55e-15 (8 ulp, the pole-slit row's seat
corner at 6 periods). The exception is `topo`
`mate5_cyl_eps_rung::a_far_peg_levers_its_tilt_from_its_own_origins`, a
peg a kilometre from the origin tilted at the ε rung: `u` from `1.2` to
`1.1999999999345605`, 6.5e-11, against ε 1e-9. Its verdict holds. No
body was found whose end stands off its joint by more than ε, so this
row is P3. These are counts on the suites as they stood, with no guard.

## The question it leaves

Should the lift (or its readers) refuse, or report, when an image's end
stands off its joint by more than a stated bound, and what bound: a
rounding of the joint's magnitude, the band, or ε?
