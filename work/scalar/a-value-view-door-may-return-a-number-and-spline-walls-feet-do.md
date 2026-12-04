---
id: a-value-view-door-may-return-a-number-and-spline-walls-feet-do
kind: issue
title: Code a dual reaches through its value view may return a number: SplineWall's chart feet re-enter T through from_computed
status: closed
opened: 2026-11-25
priority: P1
cost: M
parent: from-computed-claims-a-zero-tangent-at-a-dual
branch: scalar/a-value-view-door-returns-a-selection
closed: 2026-12-04
pr: 8148
---


From the design fork ruled on `[ev]` PR 7719 (2026-11-25), after Ev asked whether handing a dual's base value to other arithmetic is sound ("this kind of thing is constantly sneaking in semantic errors into the dual code"). DL5.3 now says: "Code a dual reaches through its value view returns a selection and nothing else, by its return type: no `T` comes back, since a number solved on the value and re-entered as a `T` would claim a zero tangent."

Both designers audited every non-test caller of `value_view()`, `without_tangent()` and `value_channel()` by reading (nothing run). Selections, and right: `spline_incidence.rs`'s doors; `topo` `spline_trim.rs`, `spline_region.rs`; `pcurves_rings.rs` (an integer deck shift; inside `side`, a window half-width is entered as a `T` by `from_computed` to read arms over: a place held as a `T`); `sweep/src/skin.rs` (a sort order); `geom/src/curves/fit.rs` (a grouping by value equality); `geom/src/curves/banded.rs` (error payloads). Not classified: `geom/src/curves.rs` `clamped_view((t0.value_channel(), t1.value_channel()))`, a net cut at `f64` parameters, argued right to first order and unverified.

**The live instance:** `crates/topo/src/ring_path/spline_wall.rs`. Feet are found on an `f64` shadow chart, then entered with `T::from_computed(u)` into `outward` normals and the `piece` iso curves, so `IsoPiece<T>` and `Path<T>` exist as `T` values with a frozen foot. Today they are only decided on (path parity to a `RingSide` in `chord_join.rs`; the side of a normal), so no wrong tangent is live; any consumer that stored one would be silently wrong. Not every reader of `Path` was traced.

Asks: (1) `SplineWall`'s feet become `f64` places (DL5.2's place row), and what is built on them returns a selection; (2) the rule held by type: a sealed bound on what a value-view door may return (`Sign`, a side, `bool`, integers, plain enums), or a gate that reds on a `T` in such a return; (3) classify `clamped_view` and the `pcurves_rings` half-width.

## Landed by `scalar/a-value-view-door-returns-a-selection`

**(1) The feet are places.** `SplineWall`, `IsoPiece` and the new `WallPath` are declared over `V: Real<Value = V>`, a scalar with no tangent, which no dual meets. A build at `T` holds `Carrier::Wall(SplineWall<T::Value>)`, made from the surface's value view, and `Carrier::paths` returns `CarrierPath<T>`, whose wall variant holds a `WallPath<T::Value>`. A reader is handed `CarrierPath::lean` (a `Sign`) and `CarrierPath::parity` (`Option<bool>`). `Path<T>` is a quadric's path alone: `Piece::Iso`, `Path::reach`, `Carrier::lean_lever` and `SplineWall::outward` are gone, and `IslandReading` holds the face's sense and the chord's travel in place of a left normal, so the wall's normal is read at the path's own arrival foot. The five `from_computed` sites are one crate-private place step (`spline_wall::at_place`, bounded `Value = V`).

**(2) How the rule is held.** By type: what is read on a value view is typed at `T::Value`, which generic code cannot turn into `T` (`geom::places`' two `compile_fail` rows with their controls; `geom-core`'s `no_fn_of_the_three_scalar_trait_files_returns_self_from_its_value_scalar`). An `f64` read off a view re-enters only through `from_computed` or `from_f64`, which their gates list (`from-computed-sites.sh` plants that shape in its self-test). A sealed "selection" bound on a door's return was not chosen: about twenty of the callers audited return value-typed structure (`Places<T::Value>`, `RayCrossings`, `CoMeeting`, `Vec3<T::Value>`) to a reader that selects several calls on, so a bound on the first return would refuse sound code or need those readings restructured. Not seen by this: a lift at a concrete scalar (`Dual::new`, as the stored crossing's dual side does by design), code bounded `Value = T` (where the two types are one and no dual reaches), and the `owed` sites still on the `from_computed` list.

**(3) Classified.**

- `geom/src/curves.rs`, `Curve3::clamped_net`'s `clamped_view((t0.value_channel(), t1.value_channel()))`: right, exactly and not to first order. The cuts are not arguments of the curve the view states: knot insertion restates the loop over the span and moves no point of it, so the view read at a parameter `t` carries the loop's own derivative there whatever tangent the span's ends carry. Verified by `periodic_nurbs`'s `at_a_dual_a_clamped_view_reads_the_loops_derivative_wherever_it_is_cut` (the view against the loop's dual point and a central difference, inside the two-turn opening and whole turns on). Two limits, neither this call's: the view's own end knots are the cuts' values with no tangent, so a reader takes the span from the edge's parameters, as `EdgeCurveSpec` and `SplineArc` do (`view.domain()` is `f64` by type; the knots read as `T` through `knot_values()`); and the whole-turn shift is frozen where a period carries a tangent, which `a-periodic-views-whole-turn-shift-is-a-count-of-its-period` owns.
- `topo/src/pcurves_rings.rs`, `Outer::side`'s `T::from_computed(room[1])`: a place held as a `T` (DL5.2's place row), sound in what it returns and still owed its move. Nothing built on it is stored or returned: `rv`, the window's ends and the arms are locals, `side` returns `Side`, and its one caller keeps integer deck counts. The move is not small (the arms are read beside the chain's `T` pieces in `ray_parity_as`), so it stays on `a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel`, which has the trace.
