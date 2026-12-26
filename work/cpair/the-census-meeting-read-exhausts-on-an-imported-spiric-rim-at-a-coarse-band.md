---
id: the-census-meeting-read-exhausts-on-an-imported-spiric-rim-at-a-coarse-band
kind: issue
title: the census's edge-meeting read exhausts on an imported spiric rim at ε = 1e-6
status: closed
opened: 2026-11-18
priority: P2
cost: H
closed: 2026-12-26
---


Found by `importgate/build` (the build that makes every imported edge's
carrier by the kernel's own constructions).

## What

`crates/step-import/tests/spiric_roundtrip.rs`
(`a_spiric_rim_exports_as_a_spline_and_reimports_at_its_volume`)
builds a vessel cavity natively whose two plane × torus rims are
`Curve3::Spiric` carriers, exports it (the rims as B-splines), and
imports it again. The build now reads each rim back as its plane ×
torus section, a `Curve3::Spiric` (`geom_brep::plane_torus_section`,
through `topo::section_near`), with the native rim's carrier fields
(centre, axis, `u_ref`, radii, offset) and the same arc. At ε = 1e-9
and 1e-12 the imported body passes the aggregate gate. At ε = 1e-6 the
tier-3′ census refuses it:
`TierInvalid { errors: [CensusUnsupported { subject: Entity(Edge(..)),
cause: Meeting(MeetUnread(Unsettled(Exhausted))) }, ..] }` on the rims
and the edges they meet. Whether the native body, the same rims as
carriers, passes the same census at 1e-6 is not yet measured; before
the build the import carried the file's B-spline rims, and the census
read their meetings.

The parameter window is not the difference: the import first stored
the rim on `(5.39, 7.17)` where the native stores `(−0.89, 0.89)`, and
reading the spiric's start within half a turn of zero
(`step_import::geometry::endpoint_params`) leaves the refusal
unchanged. What differs between the two bodies at the rims is not yet
measured (the vertices are the build's roots, within rounding of the
native's).

## Where it stands

The test pins the 1e-6 cell as that refusal; the default and fine
bands measure the volume.

Moved from RESTREAD to CONTACTHOLD on 2026-11-20, by `git mv`, when RESTREAD merged into CONTACTHOLD: RESTREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CONTACTHOLD carries.

Moved from `work/contacthold/` to `work/cpair/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

- 2026-12-26 — On main at 65f3eb35a the body imports at ε 1e-6, so
  `spiric_roundtrip`'s `a_spiric_rim_exports_as_a_spline_and_reimports_at_its_volume`,
  which pins this refusal, is red there. Seen by the IMPORTGATE lane of
  PR 11366, whose change does not move it.

## Closed (2026-12-26): the refusal is gone from main

On main at `53ceeca607d`, at ε = 1e-6, the row went red because its pinned
refusal did not come: `import_step` answered `Ok(Solid { .. })`. What
changed it was not bisected. `export/spiric-fourth-order` takes the pin out,
and the imported cavity then holds its volume at 1e-6 as it does at 1e-9 and
1.37e-12.
