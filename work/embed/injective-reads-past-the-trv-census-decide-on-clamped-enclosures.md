---
id: injective-reads-past-the-trv-census-decide-on-clamped-enclosures
kind: issue
title: injective.rs reads newer than the TRV census decide on wall-image and jet enclosures that may clamp
status: closed
opened: 2026-11-01
priority: P2
cost: M
closed: 2026-12-22
---


Found by TRV (`clear/trv`) while re-pinning `geom-core`'s
`certified_endpoint_census` (`ROSTER`) for `crates/topo/src/injective.rs`.
TRV made every value the clearance engine lifts refuse unless it
certifies (`clearance.rs` `certified_lift`, read by `window_of` and
`boundary_of`), so a presentation's carrier and boundary certify. Reads
added to `injective.rs` after the census lane's classification
(`clearance-lifts-trv-brackets-and-reads-their-ends`) were not examined
beyond that. Two of them read an enclosure computed FROM certified
inputs that can still come out `Trv` with ordinary ends:

- **`Wall::on`'s `u` arm** (`injective.rs`, `impl Wall`): `f` from
  `geom::spiric_radial` is a square root of `(R + r·cos t)² − d²`, which
  clamps where the enclosure of the radicand dips below zero. Its reads:
  `present_wall`'s `held` against `within(held, x)` and the `g` hull
  `(cu.0.min(g.lo()), cu.1.max(g.hi()))`; `graph_read`'s `inside` and
  `rb` where `g` is a wall image. A clamped `f` is a sound bracket of the
  defined values, so the question is whether a decision there needs the
  enclosure to be of the whole parameter range.
- **`speeds`** (`injective.rs`): `[ju.norm().hi(), jv.norm().hi()]`
  mints `f64` levers from `rect_jet`, read by `leaves_line` and
  `leaves_graph`. (The two slivers that read it, or kept it as its
  interval, are gone with the sliver: `embed/remeter`, PR 7329.) Over a
  certified analytic carrier the jet has no clamping operation, and a
  rational net's zero-crossing weight gives an infinite end, which the
  norm's `hi` carries, so it may be sound as it stands; that argument
  is not checked against `geom::NurbsSurface::rect_jet`.

Also newer than the census and read at R1 only: `meets_range`,
`widened`, `within`, `present_line_corner`'s `across`/`along`,
`reach_of`, `run_on` (behind `along`'s ask). Each is a helper or a read
of a lifted value; list them here if one turns out not to be.

Close by asking or arguing each read at its site and replacing the
census note's pointer to this row with the disposition.

## Note (2026-12-03, `embedchart/chart-image`, PR 8050)

`Wall::on` is deleted by that PR: a wall row's value is read by
`geom_brep::Pcurve::chart_box` (the spiric arm, `geom::spiric_window`'s
`f`) through `injective::ChartCurve::on`/`at`, so the clamped square
root this row names now lives in `geom_brep`'s spiric box. The claim
is unchanged.

## Note (2026-12-05, `embedchart/endpoint-census`, PR 8295)

The chart-row half is closed: `injective::bounds`, the one door every
`ChartCurve` box is read through (`raw`, `rate`, `deck`), now refuses a
box with an end that does not certify, and `ChartCurve::at` and `rate`
read a refused box as the whole line, which no strict read passes. So
`present_wall`'s and `present_walls`' `g` and reach, `graph_read`'s,
`runs`', `Ends::before`/`after`, `narrow`, `reach_of` and the
`meets_range`/`widened`/`within` helpers over them read a certified
image or the whole line. The spiric's clamped square root (in
`geom_brep`'s `chart_box`) is refused by that ask rather than argued.
Row: `presentation_rows::a_chart_rows_box_that_does_not_certify_is_the_whole_line`.

What remains is `speeds` (2 reads, `[fx.norm().hi(), fy.norm().hi()]`),
the jet bound minted as `f64` levers; the census's roster note for
`injective.rs` names it as this row's.

## Closed 2026-12-22

`Bounds::lo`/`hi` and `certified_endpoint_census` are gone: `Bounds::ends` answers `None` for a value that does not certify, at every scalar, and the one read that does not ask (`SpanLocate::unasked_ends`) is listed in `clippy.toml`, each production use giving its reason. `injective.rs` reads every end through it, so no decision there is taken on a clamped enclosure.
