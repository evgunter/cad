---
id: a-corners-vertex-gap-past-its-rectangles-side-is-read-with-the-rectangles-partials
kind: issue
title: A corner's vertex gap whose other end lies past the rectangle's side is metred by the rectangle's partials, which bound nothing there on a spline net creased at that side
status: open
opened: 2026-12-21
priority: P3
cost: M
---


`on_vertex` (`crates/topo/src/injective.rs`) decides a corner's two
points at its vertex one point where `‖Φ_u·d_u + Φ_v·d_v‖`, with the
chart's partials enclosed over the caller's rectangle `R` (`rect_jet`),
is within the band. That bounds the image distance wherever the chart
segment between the two points lies in `R`. The other edge's end may lie
past `R`'s side by the gap itself (the concession its doc states), and
there `R`'s partials are carried over the gap.

- On a chart smooth across that side, the error is of second order in
  the gap.
- On a spline net creased at `R`'s side it is unbounded in principle.
  Shown at the helper (PR 9703's second review, probe
  `a_gap_past_the_rectangles_side_on_a_kinked_net` on
  `embed/strut-review-7c233b`, `8646a2f81a`, not merged): a C0 degree-1
  net whose speed along `u` is 1 before the knot at `u = 0.5` and 1000
  past it, `R = (0.4, 0.5) × (0.4, 0.6)`. A gap of `1e-11` past the side
  reads `1e-11` m, one point; its image is `1e-8` m, `10·ε`. Not
  reached through a caller.
- The same holds under the measure before PR 9703 (each axis's gap
  levered by its speed over `R`, summed): both read `R`'s partials.
- The strut's union (`sweep`
  `a_split_through_a_wrap_edges_vertex::the_strut_unions_are_embedded_through_their_seam_vertex`)
  goes through the case: in `leaving_edge`, 24 of its 160 gapped
  readings had the other edge's end outside `R`, and 11 of those read
  one point. On its cylinder that is harmless.

- `grows_off_line` walks a corner's other edge over its reach widened to
  that edge's own start (PR 12100), and still metres by the partials over
  the reach as it was: the gap (`on_vertex` in `leaves_line`), and the
  depth at order two (`bends_onto_face`), whose piece at the vertex may
  start past the reach's side by the gap.

A fix would read the partials over `R` widened to both points (as
`graph_read` already widens its cell to the vertex and to the other
edge's start), or refuse a gap whose end lies
past `R`. Either changes which cells present, so it wants a row on a
creased net through a caller first.
