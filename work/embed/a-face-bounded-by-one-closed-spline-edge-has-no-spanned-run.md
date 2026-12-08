---
id: a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run
kind: issue
title: A face bounded by one closed spline edge reads no run from it
status: open
opened: 2026-11-23
priority: P2
cost: M
---


The embedding question's extent is the narrower face's run from the
shared edge (`geom_brep::BoundaryStations::run_from_edge`), read at the
face's boundary stations. A face whose whole boundary is the shared
edge has every station on it; for a circle, an ellipse and a spiric
oval the spanned bound stands in (`geom_brep::centre_line`,
`wedge_reach::crosses_oddly`: the face meets the line through the curve's
centre). A closed spline rim
(`Curve3::Periodic`, or a clamped spline closed on one vertex) has no
centre the bound can name, so such a face would read a run of about
zero from its rim, and a pair levered at it would not certify. That is
read off the code (`geom_brep::is_centred_oval` admits three kinds),
not measured: no such body has been built and asked.

No body of `crates/sweep/tests/self_intersection_proves_injectivity.rs`
or of the tour's 85 stops builds one (2026-11-23, `embed/verdict-read`:
every loft and duct cap there is bounded by several edges, and reads
its run at the others' middles). A capped tube swept from one periodic
profile is the shape expected to; not built.

The crossing count reads any boundary; what is missing for a spline rim
is the line: one the rim stands off, chosen without a centre.

## Measured (EMBEDWALK, 2026-12-07)

Such a body is built and asked: the tube through the ball of
`a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`.
The ball's cap inside the tube is bounded by the one closed edge where
the tube meets the ball, which is no conic. Its run from that edge is
a rounding, and the pair's extent (`injective::extent_of`, the lesser
run) reads it: about `1.1e-16` for `A ∖ B`, and `0` to `1.4e-17` for
`A ∩ B` and `B ∩ A`. Traced on main with the departure probe
(`embedwalk/sphere-probe`, `clearance::embedded` of each op's solids at
the gate's budget).

- At depth 39, along that edge, a plane through the shared cell signs
  the cylinder piece positive and the cap negative, each at a rate of
  about `0.6` (`ra(APositive[6.009e-1,6.032e-1],ANegative[6.050e-1,6.106e-1])`).
  `parts` then levers the rate at the extent: `1.34e-16`, which is not
  decided past the band. So the pair splits.
- Every touching pair along the edge reads like that, at every depth,
  so the walk halves the whole edge to the depth floor. `A ∖ B`, each
  of its two solids: **12,889 splits, 1,932 s** (probe runner, traced,
  run 47914614481). It refuses `Uncertified { Departure, Edge }`. The
  ∩ asks refuse the same way at a depth-14 cap (375 splits, 360 s, run
  47904538468).
- Both faces are presented by their rows along the edge
  (`Form::Row`), so the carrier arm signs neither either way. The
  plane is what reads them apart, and the lever is what is missing.

This is the cost the gate's Cylinder/Sphere refusals carry
(`work/embedwalk/a-refusing-departure-ask-spends-minutes-before-it-refuses.md`,
closed; the tube-through-a-ball row there is 353 s). The ringed wall
(`a_ringed_wall_divided_by_a_carried_chord`, 373 s there) reads it too:
its ∩ and `B ∖ A` asks refuse after 381 to 442 splits at a depth-14 cap
on Sphere/Cylinder pairs whose extent is `0` or `2.8e-17` (run
47929651305). The dearest row there, `cylinder_sphere_frame`'s (639 s),
was not traced; its balls cut a cylinder wall the same way. Main asks
no Boolean's result this question; the gate (`embedgate/gate`) does.

EMBEDWALK measured this as the cause of the gate's Cylinder/Sphere
minutes, and recommends raising this row's priority. The decision is
EMBED's. The walk-side option, refusing such a pair early instead of
halving it to the floor, is EMBEDWALK's row
`work/embedwalk/a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor.md`.
