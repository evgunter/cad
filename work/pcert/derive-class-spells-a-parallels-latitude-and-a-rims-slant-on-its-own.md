---
id: derive-class-spells-a-parallels-latitude-and-a-rims-slant-on-its-own
kind: issue
title: derive_class reads a sphere parallel's latitude by asin and a cone rim's slant by its own helper, beside the chart's one table
status: open
opened: 2026-11-04
priority: P2
cost: M
---


Found by the sweep of `the-projected-image-inverts-chart-points-by-a-second-spelling` (D3, "One reading per question"). The chart's channels are spelled once, in `geom::ChartChannels::read` (`crates/geom/src/chart_point.rs`), the table `geom::ChartInverse::point` reads; it decides nothing, and the caller names each angle (in its window, or on a branch with `geom::Azimuth::about`).

## What

`derive_class` (`crates/geom-brep/src/pcurve_cache.rs`) reads its circle classes' phases through `Azimuth` and `place.phase`, but two channels are spelled on their own:

- the sphere parallel's latitude as `polar = (wa / radius).asin()` (~10208), where the table reads `atan2(h, ρ)`;
- the cone rim's slant through `rim_slant` (~5921, `h·cos α + σ·ρ·sin α`, also read by `incidence` ~6127), the table's cone `v` written a second time.

## Owed

Read both through `geom::ChartChannels` (a circle point's frame-local components, then the window), or state why a class's closed form is exempt. `pcert/one-ruling-reading` is in `derive_class`'s line arms; take this after it lands.

## Read 2026-12-26 (nothing run)

Both spellings still stand. `derive_class_zero`'s sphere-parallel arm reads
`(wa / radius.get()).asin()`; the table's sphere arm
(`ChartChannels::read`) reads `Azimuth::of(h, rho)`. They are different
readings of a circle a little off the sphere: the first takes the chart's
radius, the second the point's own `ρ`. So the swap can move a latitude's
bits, and near a pole by more.

`rim_slant` has two callers left, both of the cone rim: `derive_class_zero`'s
circle arm and the closed bound's `Derivation::ConeRim` arm. `incidence` no
longer calls it. Its formula is the table's cone `v`
(`h·cos + σ·ρ·sin`), term for term, so that half is a change of spelling;
both callers have to move together, since the bound re-reads the slant the
derivation minted.
