---
id: a-spheroid-writes-exact-step-as-a-surface-of-revolution
kind: unit
title: A spheroid face writes exact STEP: SURFACE_OF_REVOLUTION over its half meridian
status: closed
branch: ovoid/spheroid-step
pr: 11607
opened: 2026-11-22
closed: 2026-12-26
priority: P0
cost: E
parent: an-ovoid-cannot-be-authored
---



Unit 8 of `an-ovoid-cannot-be-authored` (Ev, PR 7289). The designers:
"STEP `SURFACE_OF_REVOLUTION` over an `ELLIPSE`, exact (entity
recalled, not checked)".

## What is true when it is done

- `step-export`'s surface printer (`crates/step-export/src/writer.rs`)
  writes a spheroid face as `SURFACE_OF_REVOLUTION(name, swept_curve,
  axis_position)`, the swept curve an `ELLIPSE` in a meridian plane
  whose one semi-axis lies along the `AXIS1_PLACEMENT`, the identity of
  the locus. The writer's surface table in `crates/step-export/src/lib.rs`
  gains the row, exact.
- Every body unit 5 builds writes, and the written file parses.

## Check first

No `SURFACE_OF_REVOLUTION` printer exists (`git grep SURFACE_OF_REVOLUTION
crates/step-export` is empty on 2026-11-22), so this is the first; read
ISO 10303-42's entity before writing it, not the designers' recall.
Also no importer reads one: `step-import` refuses it as an unsupported
entity (`StepImportError::UnsupportedEntity`), so the kernel's own
spheroid does not read back. That is EXCH's
`a-surface-of-revolution-is-refused-at-import`, not this unit's.

## Rows and ground

- Changes no other row.
- Crosses EXPORT (`writer.rs`). Announce on EXPORT's log.
- Runs beside units 6, 7 and 9.
- Review: **single (STYLE)**: one printer, its entity checked against
  the standard. Difficulty **S**.

- 2026-12-23 — Banded P0: lily wall 4 (`the-lily-bud-is-an-ovoid-and-wall-4-is-deleted`) went P0 on request in chat and waits on this, and a blocker takes the band of what waits on it.

- 2026-12-26 — **It does not wait for the revolve.** Its bodies are a sphere's stretched by test support (`topo::test_support::stretched_along`), as the tessellation's were. The revolve's own bodies go to `a-spheroid-face-is-read-by-every-reader-at-rest`, which lands last.

- 2026-12-26 — **Built, PR 11607, over the half meridian and not an `ELLIPSE`.** A whole ellipse covers the surface twice, and Open CASCADE reads some wedges of it as valid solids 43 % short. The half, one rational cubic B-spline span, is as exact and covers it once. The bodies are the stretched sphere's, so "every body unit 5 builds writes" is still to be seen on the revolve's own. A cavity walled by a spheroid refuses until `a-spheroid-face-measures-its-closed-form-volume-and-area` lands, and `a_cavity_walled_by_a_spheroid_refuses` holds that. The entity was read in STEPcode's AP214 schema and Open CASCADE's source, since ISO 10303-42 itself was not reachable.
