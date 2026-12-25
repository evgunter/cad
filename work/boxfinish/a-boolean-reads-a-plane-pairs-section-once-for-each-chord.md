---
id: a-boolean-reads-a-plane-pairs-section-once-for-each-chord
kind: issue
title: A Boolean reads the section of a plane and a curved wall once for each chord, so two arcs of one circle are two curves
status: open
opened: 2026-12-25
priority: P1
---

Size M.

**What is wrong.** Where an operation's section table does not carry a pair, the
Boolean joins a plane's germs against a curved wall chord by chord, and each
chord reads the pair's section for itself: in the plane face through
`chord_join::bool_planar_chord_spec`, in the wall through `chord_join::chord_spec`
with `SectionSource::OfChord` (`crates/topo/src/boolean/join.rs`,
`split_curve`). Two arcs of one circle that meet at a vertex then hold two
statements of it (`geom_brep::StatedCurve`), so a join of the two compares their
numbers at `f64` (`carried_by_bits`) and walks over a box, and the two records
part there.

**How often.** Of the 66 joins of sweep's fast suite that equal numbers carry and
a statement does not, 27 circles are the Boolean's: 22 from the plane face's
chord and 5 from the wall's (the counts are in
`a-door-that-states-one-curve-twice-leaves-a-box-walking-a-join-its-witness-carries`).
Traced to the two functions; that all 27 come by the pairs the table does not
carry, and not by another caller, is inferred from reading `germ_branch` and its
callers. A document of editor-core's fast suite meets one such join, in the plane
face.

**What to build.** One reading for the pair of surfaces, held by the operation
beside the sections it carries (`boolean::section_table`), which both operands'
chords take. As a plane split holds one conic for a wall (`chord_join::CutFace`), its
reach has to serve every face of the pair that a chord runs in, and must be a
fact of the pair, not of which chord asks first. The type can say it: a chord
that is handed a reading has nothing to make one from, and with this row built
`SectionSource::OfChord` goes.

**Done** when the 27 circles join by their statement at `f64`, and a Boolean
over a box that joins two of them leaves its witness's record.
