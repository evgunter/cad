---
id: the-trimmed-cylinder-lane-has-no-worst-triangle-theorem
kind: issue
title: the trimmed cylinder lane has no worst-triangle theorem, so it sizes at UNPROVED_HEADROOM = ½ of δ
status: closed
priority: P2
cost: M
opened: 2026-10-25
closed: 2026-11-23
---

Filed by PRED's `mesh-sizes-each-lane-by-its-worst-admissible-triangle`
unit, which built `crates/mesh/README.md` `[mesh.sizing]`: every lane
sizes at the coarsest step its own pinned worst-triangle theorem
grants, and a lane without one carries a named `UNPROVED_HEADROOM` at
its call sites, filed as a debt. This is that debt.

**Where it is.** `mesh::trimmed::UNPROVED_HEADROOM` (0.5), read at two
call sites: the cylinder arm of `tessellate_trimmed`'s grid sizing
(`sagitta_step(δ·UNPROVED_HEADROOM, r)` for the lattice's column step)
and `mesh::chords::edge_target`, which chords every edge of a trimmed
cylinder face at the same share of δ so the trim polygon is the one the
lattice was sized beside. Both read exactly what the retired
`sizing::sizing_target` gave them, so this lane's meshes did not move
when the rule landed.

**What is known.** A lattice cell-half certifies (`cert::cert_cylinder`)
at the sagitta of the column step, so at the headroom it lands at δ/2.
A trim chord is a chord of a curve that lies on the cylinder, so its
midpoint is no farther from the cylinder than from the curve: a trim
chord's own azimuth extent is within `sagitta_step(target, r)`. What is
missing is the triangle BESIDE a trim chord. The lane's CDT is
constrained, so a triangle on a trim chord need not have an empty
circumcircle on the far side of the trim, and its apex can be a lattice
point more than one column from the chord's ends. Nothing bounds how
far, so nothing bounds that triangle's azimuth extent below the chord's
plus some multiple of the column step.

**What would settle it.** A lemma bounding the azimuth extent of a
constrained Delaunay triangle on a trim chord in the lane's lattice
metric (`trimmed::lattice_metric`, square in 3-D), in terms of the
chord's own extent and the column step; then the lattice and chord
steps solved so that triangle lands at δ, pinned beside the step in the
shape of `sizing::tests::torus_grid_steps_meet_the_bound_with_equality`,
and the factor deleted. Measuring the worst certificate of the corpus's
trimmed cylinder faces at headroom 1 would say whether the theorem
would be cheap; it is not a substitute for it.

## Moved to TESSSIZE (the curved and trimmed lanes' sizing: which density each lattice emits, and the theorem behind it) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

- 2026-11-14 — moved from TESSSIZE to TESSLANE by `git mv` when TESS and TESSSIZE merged into their successor TESSLANE (`docs/doc-ledger/tess-and-tesssize-leave-the-tracker.md`), id and body unchanged.

- 2026-11-23 — **The cylinder arm lays no lattice** (PR 7526, `chart_table::AnalyticRow::lattice_rows`). "Where it is" and "What is known" above describe a lattice that is gone: `UNPROVED_HEADROOM` is now read for the cylinder only by the chord pass (`chords::edge_target`), and the face is triangulated on its boundary points. The question this item asks becomes: what bounds the azimuth span of a constrained Delaunay triangle on a cylinder face's boundary points? Nothing does. Two boundary features a column and a half apart with free wall between them make a triangle across the gap whose certificate refuses (`mesh`'s `rowless_cylinders::two_holes_some_columns_apart_mesh_and_the_wider_gaps_by_the_correction`, and on main's rows two cells at `r = 10`, δ 0.1). The lane's correction (a point inside a refused triangle, the face triangulated again) now runs on the cylinder row, so such a face meshes rather than refuses. The lane-wide form, with the headroom deleted, is the neighbouring unit `tesslane/certificate-decides` (`a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta`).

## Closed (2026-11-23, `tesslane/certificate-decides`) — not owed

`a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta` deletes `UNPROVED_HEADROOM`: every chart-lane face sizes at δ from its chart's cell bound, and a triangle whose certificate reads over δ adds a point and the face is triangulated again, under its own round budget (`trimmed::MAX_CORRECTION_ROUNDS`, `crates/mesh/README.md` `[mesh.sizing]`). The bound this row asked for, on the triangle beside a trim chord, was owed only so that the step alone could hold that triangle; the certificate holds it now. Measured over the `mesh` suite, `sweep`'s meshing modules and `step-import` at ε `10⁻⁹`, `10⁻⁶` and `10⁻¹²`: no face is lost to the certificate, and no face takes more than 3 rounds.

Two things stay true. **The correction's termination is a budget, not a proof**: nothing bounds the rounds a face needs, and a face past the budget refuses `CertificateExceeded`. **`a-cone-face-with-a-split-side-has-no-worst-triangle-theorem`** is a walked face, sized by the walk's own theorems, and this closing does not touch it.
