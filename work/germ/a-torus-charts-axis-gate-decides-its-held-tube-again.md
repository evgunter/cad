---
id: a-torus-charts-axis-gate-decides-its-held-tube-again
kind: issue
title: The torus chart's axis gate decides a held tube's radius again on the props reader's band
status: open
opened: 2026-12-04
priority: P3
cost: E
---


Filed by GERM's `[sizes]` S7 lane (`germ/sizes-s7`), from its re-grep for
`Margin::of(radius)`-shaped rows on a surface's stored datum.

## Measured

`geom_brep::props::curved`'s `torus_chart` calls
`closure::require_axis_inside(minor, band)`, which decides
`props_chart_axis_inside` on `Margin::of(minor)`: the stored tube `r` of
a torus (`ring.minor_radius()`) or of a spindle sheet
(`sheet.minor_radius()`), read by `torus_face`, `torus_material_sign`
and `sheet_material_sign`. Both carriers hold that tube decided
positive past the band where the surface was minted
(`torus_tube_positive` / `spindle_tube_positive`, on the producer's
`Band::linear(tol)`), so on the run's band the read can only answer
`Positive`.

The row's other two sites read a computed circle's radius (a
cylinder's least rim, a torus parallel's own), not a stored datum, and
are not this.

## Why S7 did not retire it

S7 retires a check only where it re-decided a witness's fact on the same
band. The margin is the same (`r`, decided `Positive` past `Kε`), but
`torus_chart`'s `band` is handed down from four callers that were not
traced to the run's band in that PR: tier 3's curved-face sense read
(`topo::validate`, `Band::linear(tol)`), `topo::props`' `closed_form_of`
and `seam_refusals`, and `topo::cover`'s `sphere_window`. A wider band at
any of them would make the read refuse a tube the mint passed, a
different fact.

## What a fix has to supply

Trace each caller's band to `Band::linear` of the run's `Tol`; where
every one is, drop the torus/sheet call (the ring or sheet holds the
fact) and row it under the margin watch (no `props_chart_axis_inside`
classification equal to the held tube on a torus face's mass
properties). Where one is not, the read is a different fact, and its
doc should say so.

## Next to retire (PR 8230's review, 2026-12-04)

The review's first reviewer traced the band at `topo::props`' callers
and found it `Band::linear(tol)`, the run's, the same band the ring's
and the sheet's mints decide the tube on. What is left before the
call goes is the same trace at tier 3's curved-face sense read and at
`topo::cover`'s `sphere_window`, then the row under the margin watch.

## Update (2026-12-23, `boxes/one-chart-window`)

`topo::cover`'s `sphere_window` is deleted, and the cover reads no
material sign, so that trace is no longer owed. Tier 3's curved-face
sense read is the one left.
