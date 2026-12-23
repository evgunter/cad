---
id: seed-finder-home-reads-only-the-y-station
kind: issue
title: the homed seed finder reads center.y, so every z-poled fixture rolls its own scan
status: closed
closed: 2026-11-30
opened: 2026-09-08
priority: P1
cost: H
pr: 7890
branch: strut/rims-migration-rest
---


## The shape

`sweep::test_support::arcs_at` (`crates/sweep/src/test_support.rs:243`)
is the tree's one seed finder for "the circle at radius `r`, station
`y`". Its station read is `center.y` and nothing else
(`crates/sweep/src/test_support.rs:253`), pinned by
`crates/sweep/tests/review_blend4_r4_probes.rs:251`.

That is right for every fixture `revolved_about_y` mints — the axis is
+y by construction — and it is the reason four suites that pole their
bodies along **z** cannot ask the question here and each roll a scan of
their own:

- `crates/sweep/tests/m5_pr5_tilted_cut.rs:153` — `(center.z - 0.5).abs()
  < 1e-12`, then `(radius - 0.5).abs() < 1e-12`. The tightest window of
  the four, and nothing states why it is tighter than the home's.
- `crates/sweep/tests/m5_pr9_boss_union.rs:85` — `(center.z - 1.0)` and
  the radius, both `1e-9`.
- `crates/sweep/tests/review_m5_pr9_boss_probe.rs:77` — the same pair
  against a computed `seam_z`, `1e-9`.
- `crates/sweep/tests/m5_s13_pips.rs:171` — `(center.z - 1.0)` and the
  radius against `slack()` (`:47`, `max(1e3·eps, 1e-9)`), which is the
  only one of the four whose window is eps-scaled on purpose.

None of the four is wrong; each is a fixture selecting among radii and
stations it stated analytically. The defect shape is the one this
program already ruled on for the y-poled half: a caller copying any of
them copies a number nobody chose, and the copies drift — the four
windows here already disagree by three orders of magnitude.

## Superseded shapes

The row first offered two shapes: an axis argument on the home, or a
station read along the carrier circle's own frame. Both kept the
question "which circle sits at this radius and station", and the
design below retires the question instead. A rim with a name needs no
station, which is also what the consumer-door row this row once cited
asked for (it was a FILLET row that never got a file).

## Fifth instance (BLEND unit 7)

`crates/sweep/src/test_support.rs` `circle_arcs_at_z` — a z-station
scan for the extruded N-arc fixtures, homed rather than rolled per
suite, with a THIRD behaviour: station only, no radius filter and no
co-surface exclusion, guarded instead by requiring every arc found to
share one radius (its doc says why that is right for those fixtures
and not in general). It is the z-poled twin the home would absorb the
day `arcs_at` reads a station on either axis; until then it is the
fifth spelling.

## Decided

A test selects a rim by what its author wrote: the record the
fixture's builder returns, never coordinates. A revolve's rim is
"loop `l`, authored vertex `v`", read through the profile's
`CanonicalStructure::canonical_vertex` (the one authored-to-canonical
map) into `Revolved::rims`; an extrusion's is "loop `l`, top or bottom
cap", the edges that cap shares with the loop's walls
(`topo::query::edges_between`, the one implementation, which
editor-core's name emitter now calls); a boolean's, split's or blend's
is a row of that operation's own record (`BooleanNaming::seam_edges`,
the graft rows, `SplitNaming::sections`, a fillet's surviving keys).
The record gives one seed edge and `topo::query::rim_of` completes the
rim. Fixtures whose rims several suites share name them as vertex
constants (`dome_rims`, `lantern_rims`, `waisted_rims`,
`sphere_zone_rims`), and composed fixtures (`boss_of_arcs`,
`pocket_of_arcs`) read their rims once, inside the fixture.

Coordinates appear only in assertions about where the kernel put an
edge, each with a stated tolerance (`test_support::assert_circle`). The
four z-poled suites were never seed finders: they count circle edges a
boolean or split produced, and now take those edges from the
operation's record and assert each is a circle at its analytic place,
so a stray or misplaced seam edge fails. The coordinate selectors
(`arcs_at`, `rim_arcs_at`, `one_edge_rim_at`, `z_rim`,
`circle_arcs_at_z`, `circle_arcs_where`, the tour's `rim_select`) are
deleted once their last caller has moved.

## Closed (2026-11-30): every caller selects by record, and the selectors are gone

PR 7869 homed the records and moved the first suites; PR 7889 moved
the blend, band, fillet, ladder, ring-clearance and `m5_pr12` suites;
PR 7890 moved the rest (the arms, rim-door, junction, lamina and
bitdump suites, `verbs`' `param_flow`, the tour's `rim_select`) and
deleted `arcs_at`, `rim_arcs_at`, `one_edge_rim_at`, `z_rim`,
`circle_arcs_at_z` and `circle_arcs_where`, with their `bounds_census`
rows. `rg '\b(arcs_at|rim_arcs_at|one_edge_rim_at|z_rim|circle_arcs_at_z|circle_arcs_where)\b' crates demos tools`
is empty. The scans that never used those names are
`hand-rolled-rim-scans-outside-the-homed-selectors`'.
