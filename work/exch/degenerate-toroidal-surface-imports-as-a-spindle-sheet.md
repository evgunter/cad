---
id: degenerate-toroidal-surface-imports-as-a-spindle-sheet
kind: issue
title: step-import: DEGENERATE_TOROIDAL_SURFACE has no arm; it is one sheet of a spindle torus, Surface::Spindle with R signed by select_outer
status: open
opened: 2026-11-03
priority: P0
cost: M
---

(SPIRICARM, stage 1 of `horn-and-spindle-tori-have-no-representation`, the consumer rows its ruling names.)

## What

`step-import`'s entity reader (`crates/step-import/src/entities.rs`, the `TOROIDAL_SURFACE` arm) reads both radii verbatim into `Surface::Torus`, and has no `DEGENERATE_TOROIDAL_SURFACE` arm, so a file stating a lemon or an apple refuses as an unsupported entity, and one stating a spindle as `TOROIDAL_SURFACE` lands a `Surface::Torus` that tier 3 refuses (`DegenerateTorus`).

The designers' mapping (PR 6464 body, "likely; check the schema's `v` convention"): `DEGENERATE_TOROIDAL_SURFACE(|R|, r, select_outer)` is `Surface::Spindle` with `R = |R|` when `select_outer` (the apple) and `R = −|R|` otherwise (the lemon); a horn (`R = r`) is a `TOROIDAL_SURFACE` and becomes `Surface::Spindle` with `R = r`. The `u_ref`/`v` conventions need checking against ISO 10303-42.

`step-import`'s `adopt` and `chart` carry `Surface::Spindle` arms already (a signature tag; `u` periodic, `v` closed).

## Done when

The import reads both entities onto the kind they state, pinned by a file of each.

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. Three state a torus that meets itself, one as a `DEGENERATE_TOROIDAL_SURFACE` and two as a `TOROIDAL_SURFACE` with its minor radius at least its major:

- `isl-org/OpenBot` @ `75e7f8323c3b`, `body/diy/cad/glue_body/glue_connector_top_A.step` ($; MIT; sha256 `3c02307cdbc6`)
- `tscircuit/stepts` @ `66301dc95a77`, `tests/roundtrip/kicadoutput01/kicadoutput01-roundtrip.step` (; MIT; sha256 `4d21cecb5961`)
- `Open-Cascade-SAS/OCCT` @ `e9852726ce12`, `data/step/screw.step` (EUCLID; LGPL-2.1; sha256 `4b3649a4f5c4`)

A fourth, since a curved face may hold rings:
`usnistgov/engineering-design-models` @ `dc4ed1c352bf`,
`models/STEP/STI/piston/piston.stp` (ST-ACIS; US-Gov PD as asserted by NIST;
sha256 `53e51989a305`), whose `#265` is a `TOROIDAL_SURFACE` of radii 0.498
and 38.202 mm.

## Met by our own bodies (2026-12-26)

The STEP round-trip survey met this more than any other cause: at ε 1e-9, 77 of
its bodies wait on this and its export twin (38 full revolves, 34 part revolves,
3 pairs and 2 filleted caps). The smallest is a **pointed dome**: the half
profile (0, 0), (10 mm, 0), an arc to (0, 30 mm), turned once. Any arc that a
revolve turns about an axis nearer to its centre than its radius makes one: a
bullet, a lens, a domed cap. That is a normal verb on normal geometry, so the
band is P0.
