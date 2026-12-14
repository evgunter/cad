---
id: a-spline-faces-material-side-is-read-by-no-sense-gate
kind: issue
title: validate's sense gate skips every spline face, so an inverted NURBS wall is invisible at rest
status: open
opened: 2026-12-09
priority: P3
cost: H
design: true
refs: [m6-sense-gate-recorded-residuals]
---

Residual 3 of VERDICT's `m6-sense-gate-recorded-residuals` (closed
2026-12-09), the one still fully open. `crates/topo/src/validate.rs`
skips spline charts in both sense arms: the curved sense arm continues
on `surface.spline_chart().is_some()`, and the wedge arm marks
`nurbs_adjacent` contacts `ContactMark::Unmarked`.
`loft_concave_arc_walls_face_out_and_a_flip_is_invisible_below` pins
the invisibility. Since filing, the arc-loft conjunction is refused at
its caps (`the_public_sense_door_inversion_of_an_arc_loft_is_refused_at_its_caps`),
but the walls are still unread, and SPLICE's cavity reproducer is
refused through containment (`SolidOuterShells`), not by the gate.

The open problem: a spline face's flux is winding-derived and its
`sense` bit is read nowhere at rest, so the gate has no second,
certifiable encoding of the face's material side to compare against.
The skip is argued only in `validate.rs`'s comments; no ratified text
covers it. IMPORTGATE's `step-import-adopts-an-inverted-same-sense-...`
row is the import consequence.

Filed by VERDICT's triage, which closed the carrying tracker.
