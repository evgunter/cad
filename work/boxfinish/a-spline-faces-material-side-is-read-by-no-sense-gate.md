---
id: a-spline-faces-material-side-is-read-by-no-sense-gate
kind: issue
title: validate's sense gate skips every spline face, so an inverted NURBS wall is invisible at rest
status: dispatched
opened: 2026-12-09
priority: P1
cost: H
refs: [m6-sense-gate-recorded-residuals, a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10, step-import-adopts-an-inverted-same-sense-outside-the-cylinder-cone-guard]
branch: boxfinish/spline-sense-gate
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

## 2026-12-20: claimed by BOXFINISH

Decided, no longer a design question: two designers weighed it
independently and agreed (record on the branch
`analysis/design-fork/shell-role-before-its-winding`). The side reader
(rays first, the shell's volume last) stays as it is; the defect is a
face's, and check 6 refuses it. The second encoding this row says is
missing is the sign of the face's loops' signed area in its own chart,
the Green form the spline flux lane integrates
(`spline_trim::chart_side`). Re-banded P1: one rule (interior on the
left about the outward normal) read on every face kind but one.

It carries `a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10`,
closed into it.
