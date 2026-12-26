---
id: two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing
kind: issue
title: Two cones of one aperture on parallel axes whose apexes stand outside each other meet in a hyperbola, which carries nothing: two overlapping countersinks of one tool refuse
status: open
opened: 2026-12-23
priority: P2
cost: H
refs: [a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled, the-cone-poses-read-elsewhere-have-no-germ-frame]
---



Filed by `the-cone-poses-read-elsewhere-have-no-germ-frame` (branch
`sectcone/elsewhere-cone-poses`).

Two cones of one aperture on parallel axes meet in one plane's conic
(`crates/geom-brep/src/pair_section/cones.rs` `parallel_plane`): with
`Δ = k₁ − k₂` split along the axis (`a`) and across it (`b`), an ellipse
where `|a|·tan α > b` (the second apex inside the first double cone), a
parabola on it, a hyperbola past it. Two nappes opening the same way never
meet in an ellipse (the shifted nappe lies inside the other), so **two
countersinks of one tool that overlap always meet in a hyperbola** (or the
parabola between): at one depth the plane is the bisector, square to the
offset. The value lists each branch with no carrier
(`crates/geom-brep/src/pair_section/door_value.rs:287`,
`NoCarrier::Hyperbola` / `Parabola`), as plane × cone's open conic is
listed, and the carry refuses naming the conic: a germ on it refuses
`GermSectionOpenConic` (`crates/topo/src/boolean/join.rs`
`section_unbuilt`). Today the countersinks refuse first at a seam's
pierce (`a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled`).

The open conic has no curve kind (C1), the same stop as plane × cone's
(`shell/doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic`);
whatever carries that one (a certified rational quadratic arc per window)
carries this one, the plane computed.

## Done when

Two overlapping countersinks of one tool build every op in either order,
in place and moved, held to an oracle at ε 1e-6, 1e-9 and 1e-12.

- 2026-12-24 — from `shell/open-conic` (SHELL): plane × cone's is
  carried, and by the same arc this one can be. `door_value.rs`
  `parallel` already holds the `OpenConicSection`; it lists each branch
  by its vertex where plane × cone's builder (`pair_section/plane_cone.rs`)
  asks `arcs_over(region, band)` and wraps each answer in `open_arc`. Two
  things to settle before doing the same: the plane here is computed and
  carries a charged rounding, which the arc's incidence on the second cone
  inherits, and its section's bounds (`intersect::tube_bounds`) are stated
  for a plane and a cone, so the pair of cones owes the tube or a reading
  of its own.
