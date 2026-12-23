---
id: an-undecided-pose-question-is-refused-in-a-tangencys-words
kind: issue
title: the section certificate refuses an undecided pose question as R-tan, whose sentence says the carriers are tangent
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by the audit of what `section_cert`'s `of_pair_section` reads as R-tan (`crates/topo/src/boolean/section_cert.rs`).

Every `SectionError::Escalated` but a crossing's side (`SectionError::crossing_side_undecided`) and two parallel walls' gap becomes `Section::Tangent`, by the module's rule that an undecided classification margin is R-tan. The predicate's name is kept, but the sentence a user reads (`Refusal::what`) says the two carriers are "tangent or near-tangent". Some of these questions are not about a tangency:

- which of two cylinders is the thinner (`cc_thinner`), and whether their axes are parallel or meet (`cc_axes_parallel`, `cc_coaxial`, `cc_axes_coplanar`);
- whether a cone's apexes are apart or its axes parallel (`kc_apexes_apart`, `kc_axes_parallel`), its aperture's guards (`kc_cone_aperture_sin`, `kc_cone_aperture_cos`);
- a torus pair's symmetry questions (`TorusQuestion::Symmetry`);
- a spline section's march, where a certificate's limb escalates (`geom_brep`'s `whole_reading_refused`).

The refusal is right in each; only its words are wrong. `Refusal::Tangent` and `Refusal::Unordered` differ in nothing else, so no caller changes its behaviour on the reading.

**What would close it.** A refusal of its own for an undecided question, naming it, with a sentence that says the pose is too near a change of configuration to classify.
