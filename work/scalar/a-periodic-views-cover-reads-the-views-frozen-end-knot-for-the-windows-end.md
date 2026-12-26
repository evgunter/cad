---
id: a-periodic-views-cover-reads-the-views-frozen-end-knot-for-the-windows-end
kind: issue
title: A periodic cubic's cover over a window restricts its end pieces to the clamped view's end knots, which carry no tangent, and not to the window's own ends
status: closed
opened: 2026-12-03
closed: 2026-12-25
pr: 11080
priority: P3
cost: M
---



Filed by the `a-pierces-normal-is-read-on-the-value-channel` lane while
following the value-view audit's third chain (readers of a stored
clamped view's end knots), 2026-12-03. Not fixed there: the fix is in
`geom`'s cover, which every scalar's boxes read.

## What

`Curve3::cover_over` on a periodic cubic
(`crates/geom/src/cover/readings.rs:233`) takes the clamped view over
the window's point values and covers that view over the same window.
`piece_nets` (`crates/geom/src/cover/readings.rs:299`) restricts each
piece's net to its ends through `held_at` (`readings.rs:308`): where an
end's `f64` is a held knot of the spline, the end handed to
`SpanLocate::restrict_window` is the held knot, and the window's own
end only otherwise.

On a clamped spline an edge stores, the held knot is the curve's own
and has whatever tangent it was built with. On a clamped view it is the
view's end, and the view's two end knots are the window's ends entered
with no tangent (`crates/geom/src/curves/periodic_nurbs.rs:679` and
`:681`, `T::from_computed(s0)` and `T::from_computed(s1)`; the unshifted
cut is `split_at` at the same `f64`s, `periodic_nurbs.rs:651`). The
window's ends are exactly those two knots, by construction, so at a
dual the first and last piece of every periodic cover are restricted to
ends with zero tangent whatever tangent the edge's own parameters carry.

## What is and is not shown

Shown: the span is taken from the view's knots and not from the edge's
own parameters, at the one site above, for every scalar.

Not shown: that any reader takes a number of that cover as a `T`. The
readers found are boxes and hulls (`edge_cover_over` in
`crates/topo/src/cover.rs`, `aabb` at its callers), which are
selections. The chain was not followed past `Cover<T>`'s own methods,
so this row is the open end of it.

## Fixture

A `PeriodicNurbs3<Dual64>` and a window whose two ends carry a non-zero
tangent: `cover_over(window)`'s first net's first control point has the
loop's point there with the tangent of the control data alone, where
`eval(window.lo)` adds the curve's velocity times the end's tangent.
`periodic_nurbs.rs`'s
`at_a_dual_a_clamped_view_reads_the_loops_derivative_wherever_it_is_cut`
is the row beside it: it reads the view at parameters of its own, never
at the view's end knot.

## The choice

`held_at` prefers the held knot so a piece that ends at a knot ends at
that knot's own value at an enclosure scalar. For a view, the end knot
stands for the window's end and holds less than it. Either the periodic
arm hands the window's ends to the view's cover in place of the knot, or
a cover is declared a value-channel structure (DL5.3) and holds no
tangent to get wrong.

## Closed, 2026-12-25

A loop's view is cut at its ends in the scalar, so its end knots are the
window's own ends, and `held_at` answers the same value either way. The
fixture above is the row `a_loops_cover_ends_with_its_windows_motion`
(`crates/geom/src/cover/tests.rs`): inside the two turns, whole turns off, from
a knot, and over the base turn.
