---
id: a-cone-faces-walk-window-is-its-whole-turn
kind: issue
title: A cone face's walk window is its whole turn in azimuth; the cylinder's bounded-side reading carries over only with a radius floor and a nappe guard
status: open
opened: 2026-12-03
priority: P3
cost: E
---


## Finding

From EMBEDSMOOTH lane cylinder-window (branch
`embedsmooth/cylinder-window`), its §5 sweep. Not measured on a body;
no refusal is traced to it yet.

`clearance::window_of`'s `Surface::Cone` arm gives every cone face
`full_turn()` in `u`. A cylinder face's `u` now takes the span its
boundary's chart images cover, on the face's bounded side
(`cover::bounded_chart_window`, through `cover::bounded_side_loops`
and `cover::periodic_chart_window`, the torus's one home), widened by the chord
slack `π·envelope/r`, which holds because the two surface points the
pullback compares lie on circles of the one radius `r`. On a cone the
same window would leave the same sliver past a ruling at `u = 2π` that
the cylinder had (`work/embedsmooth/a-cylinders-whole-turn-window-leaves-a-sliver-past-its-ruling-at-an-arcs-end-vertex.md`).

## Why it was not carried over

The cylinder's argument holds on a cone only with two guards it does
not need:

- **A radius floor.** The chord bound compares two points at radii
  `ρ₁`, `ρ₂` about the axis; their projected distance is at least
  `2·min(ρ₁, ρ₂)·sin(δu/2)`. The pcurve point's radius is
  `|v|·sin α` over the images' `v` hull, and the pulled-back point's
  is at least that less `2·envelope`, so the slack is
  `π·envelope/ρ_min` with `ρ_min = min|v|·sin α − 2·envelope`, decided
  positive, and the whole turn where the hull reaches the apex.
- **A nappe guard.** The nearest carrier point of a boundary point may
  lie on the mirror nappe, whose chart azimuth is the geometric one
  plus `π`. The two nappes stand at least `|v|·min(1, sin 2α)` apart at
  slant `v`, so `2·envelope` below that keeps both points on one nappe.

Cones and apexes are EMBED's for now (EMBEDSMOOTH's `program.md`
`keep_out`), and the window is this program's file.

## What closing it takes

Either a cone arm, with both guards and a
row that samples a seam-wrapping cone patch inside its window (the
cylinder's `clearance::seated_windows::a_cylinder_window_holds_its_face_and_ends_where_it_does_across_the_seam`
is the model), or a body whose cone face refuses on a sliver past its
ruling to drive it. The arm is one more case of `cover::ChartChannels::of`, a `u`
channel on the radius floor, behind the nappe guard. The door, the
fold and the finisher are shared.

## 2026-12-20: the cylinder's bounded side no longer needs straight images

`embed/share-nothing-parts` lets a cylinder face take its loop's span
as its window whatever its images' shapes. A cylinder's chart is
unbounded along its axis, so a bounded face is its closed loop's
bounded side, with no area read (`bounded_side_loops`,
`crates/topo/src/cover.rs`).

That does not reach the cone. The cone has no chart channel
(`ChartChannels::of`), since its chord slack needs a radius that falls
to zero at the apex, and `window_of` gives it the whole turn without
asking. The radius floor and nappe guard this row names are still what
it needs.
