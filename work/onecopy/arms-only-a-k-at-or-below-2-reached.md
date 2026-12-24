---
id: arms-only-a-k-at-or-below-2-reached
kind: issue
title: Arms that only a band of K ≤ 2 reached stand unreached now that no run admits one
status: open
opened: 2026-12-24
priority: P4
cost: M
---

Left by `ks-admitted-floor-rises-above-2`: K is admitted strictly above 2
(`geom_core::tolerance::K_FLOOR`), and each arm below was, by the
argument beside it, reached only at a band of K ≤ 2. A caller can still
hand such a band to the doors that take a `Band`, and some unit rows do,
so none is dead code to the compiler. For each: keep it as the typed
answer for a hand-built band, or retire it to the row-4 panic (DESIGN
D2) with the argument, and its test with it.

- `sweep`'s `RevolveError::WallRadius` with `RadiusRefusal::Band`
  (`revolve/axis.rs`, the pinned start of a wall parallel to the axis).
  Its one row,
  `revolve_errors::a_wall_parallel_to_the_axis_from_a_pinned_vertex_has_no_radius`,
  ran at K = 1.5 through admission and is retired. The variant and its
  Python tag `wall_radius` remain.
- `topo`'s `WallBend::Flat` arm in `splitting/rules.rs`, after a decided
  osculation margin.
- `boolean/sectors.rs` `bisector_zero_refusal`, read from
  `vtxfac::resolve_on_entries` and `recl::resolve_bisector_graze`.
- `boolean/factored_crossing.rs`, the definite sign of `InBisector`.
- `contain::ArcEndGaps` where every end lies at a corner (the band's own
  parting), with its arm of `validate::arc_end_clear_of_corners`.
- `geom_core::BandError::Empty` from the tolerance-coupled constructors:
  a run's K collapses no scale. `Band::new` still returns it.
