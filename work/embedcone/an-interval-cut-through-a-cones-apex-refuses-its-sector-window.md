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
`SplitError::Reduce(SliverSector { vertex: 1v1, face: 2v1, reading:
Escalated(Indeterminate { margin: Enclosure { lo: -1.53e-15, hi: 2.0 },
predicate: "sector_apex_window" }) })`. The same cuts build at f64. It
holds on both sides of the cut, at a twentieth of a radian past the
graze as at a thousandth, on the unit 45° cone and on one off the
dyadic grid (`r = 0.7`, `h = 0.9`): 32 of 32 asks, hosted `probe.yml`
run `48462706011`.

The enclosure is the chord `2·sin(w/2)·sin α` that
`sector_shape::ruling_chord` (`crates/topo/src/sector_shape.rs:154`)
reads of the window `w = apex.azimuth_from(next, own)` in
`apex_shape` (`crates/topo/src/sector_shape.rs:179`). An upper end of
`2.0` at `α = 45°` is the chord of a half turn and more, and a lower
end at zero the chord of none: the window's `Interval` reads both, so
the azimuth straddles its branch cut, where f64 reads one end of it.

## What is needed

Read where `azimuth_from` straddles at `Interval`, and whether the
window can be decided off the bounds' own sides as f64 decides it. The
pins that hold this refusal:
`a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`
and `two_slivers_cut_through_a_cones_apex_through_one_another_cross`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`, helper
`the_apex_window`). Related, at f64 in the band:
`work/splitdoor/an-extremal-ruling-within-the-band-of-a-window-bound-refuses-a-clean-secant.md`.
