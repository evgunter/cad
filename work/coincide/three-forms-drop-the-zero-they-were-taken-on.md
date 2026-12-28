---
id: three-forms-drop-the-zero-they-were-taken-on
kind: issue
title: An offset's carried corner and sphere seam, and a loft's pinned corner, do not name the Zero they were taken on
status: open
opened: 2026-12-24
---

Found by reading, in a search of `crates/{profile,sweep,geom-brep,topo}/src`
for a decided Zero that picks a form (after PR 10743's review found one).
Not run: no document has been shown to prove something false through them.

`docs/DESIGN.md` `[coincidence.structural]` asks a proof to answer for every
Zero that gave a form it reads. These take a form on a Zero and drop the
margin:

- `crates/topo/src/offset_axial.rs`, `OffsetAxialRead::AzimuthCarried`: a
  moved corner is placed at its old azimuth (`return Ok(p)`), exact only
  while the plane still passes there. The touch that led there is dropped
  with it.
- `crates/topo/src/offset_axial.rs`, `OffsetAxialRead::SeamConcentric`, in
  both arms that ask it: a sphere's seam moves as a circle of radius
  `r + d` about its own centre, which is the moved sphere's only while the
  two centres are one.
- `crates/sweep/src/loft/stacking.rs`, `corner_pinned`: two placed corners
  that read as one point become one vertex, and the answer is a `bool`.

Most other sites mark the form, refuse on the other signs, or read the sign
to choose cells. The parts of `geom-brep` and `topo` that read pairs for
their sign alone were skimmed and not read arm by arm.

**Done when** each carries its Zero (`geom_core::scalar_map::resting_on`)
with a row beside `crates/sweep/tests/a_form_names_the_zero_it_was_chosen_on.rs`,
or a line says why none is reached. The class itself is
`nothing-tells-a-new-construction-to-name-the-zero-it-took-a-form-on`.
