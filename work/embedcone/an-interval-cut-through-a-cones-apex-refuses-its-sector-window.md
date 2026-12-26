---
id: an-interval-cut-through-a-cones-apex-refuses-its-sector-window
kind: issue
title: A cone cut through its apex at Interval refuses SliverSector at sector_apex_window on every cut, where f64 builds
status: open
opened: 2026-12-09
priority: P2
cost: M
---


## Finding

Filed by lane `embedcone/apex-planes` (2026-12-09). Every cut of a
whole cone through its apex that the lane's pins ask, at `Interval`,
refuses in the split before a body is built:
`SplitError::Reduce(SliverSector { reading: Escalated(Indeterminate {
predicate: "sector_apex_window", .. }), .. })`. The same cuts build at
f64. It holds on both sides of the cut, at a twentieth of a radian past
the graze as at a thousandth, on the unit 45° cone and on one off the
dyadic grid (`r = 0.7`, `h = 0.9`): 32 of 32 asks, hosted `probe.yml`
run `48462706011`. The margin's enclosure reads `[−1.5e-15, 2.0]` on
the unit cone and `[…, 1.4]` on the one off the grid: in each, from
zero to twice the base radius.

The predicate is the chord `2·sin(w/2)·sin α` that
`sector_shape::ruling_chord` (`crates/topo/src/sector_shape.rs:154`)
reads of the window `w = apex.azimuth_from(next, own)` in
`apex_shape` (`crates/topo/src/sector_shape.rs:179`), levered at the
corner's arm. **Cause untraced.** An enclosure from zero to the full
`2r` reads every window from none to a half turn; one guess is that the
window's `Interval` straddles the azimuth's branch cut, where f64 reads
one end of it, but nothing here has traced `azimuth_from` at this
vertex.

## What is needed

Trace `azimuth_from`'s reading at the apex vertex of these cuts at
`Interval`, and decide whether the window can be decided off the bounds'
own sides as f64 decides it. The pins that hold this refusal:
`a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`,
`a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose`
and `two_slivers_cut_through_a_cones_apex_through_one_another_cross`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`, helper
`the_apex_window`). Related, at f64 in the band:
`work/splitdoor/an-extremal-ruling-within-the-band-of-a-window-bound-refuses-a-clean-secant.md`.

## Read 2026-12-26 (nothing run)

Where the wide window comes from: `ConeApex::azimuth_from`
(`crates/topo/src/sector_face.rs`) takes `a = atan2(d·e2, d·e1)` and returns
`a.select_le_zero(a + tau, a)`. `Interval::select_le_zero` hulls both arms when
`a` is not of one sign, so an `a` within rounding of zero gives a window from
about 0 to about 2π, and `ruling_chord` reads `sin(w/2)` of it: about 0 to 1.
That is the recorded margin, `[−1.5e-15, 2.0]`.
So the guess above (atan2's own branch cut, at a half turn) does not fit: that
gives `a` in [−π, π], a window in [−π, 3π] and a margin down to about −2r.
What makes `a` straddle zero is not traced. Two directions equal to rounding would
do it, but then f64's window is near 0 or 2π too, both with a chord near zero,
and f64 builds; so either f64 does not ask this at the same corner, or the
`Interval` directions are themselves wide there.
Next step: print `d·e1`, `d·e2` and `full_circle` at the refusing corner at both
scalars.
