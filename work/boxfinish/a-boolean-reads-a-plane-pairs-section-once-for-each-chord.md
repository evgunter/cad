---
id: a-boolean-reads-a-plane-pairs-section-once-for-each-chord
kind: issue
title: A Boolean reads the section of a plane and a curved wall once for each chord, so two arcs of one circle are two curves
status: dispatched
opened: 2026-12-25
priority: P1
pr: 11972
---

Size M.

**What is wrong.** Where a plane's germ against a curved wall runs along a conic
edge of one solid, the Boolean joins it chord by chord, and each chord reads the
pair's section for itself, though the operation's section table holds it
(`germ_branch` in `crates/topo/src/boolean/join.rs` passes such an edge by): in the plane face through
`chord_join::bool_planar_chord_spec`, in the wall through `chord_join::chord_spec`
with `SectionSource::OfChord` (`crates/topo/src/boolean/join.rs`,
`split_curve`). Two arcs of one circle that meet at a vertex then hold two
statements of it (`geom_brep::StatedCurve`), so a join of the two
walks one onto the other at every scalar, which costs time and which a wide box
can leave undecided.

**How often.** Of the 66 joins of sweep's fast suite whose edges had equal
numbers and no statement in common, 27 circles are the Boolean's: 22 from the plane face's
chord and 5 from the wall's (the counts are in
`a-door-that-states-one-curve-twice-leaves-a-box-walking-a-join-its-witness-carries`).
Counted again on 2026-12-27, at 05a0202232b: 339 chords of that suite take the
two lanes at `f64`. Every one runs along an edge of one solid, and the table holds
the section of its pair. A document of editor-core's fast suite meets one such join, in the plane
face.

**What to build.** One curve for the pair, which both operands' chords take,
chosen once over everywhere that the pair's faces can meet, and held
(`[one-way.region]`). The table's section is one already, and a germ inside a
face of each solid rides it. Along an edge the other candidate is the edge's own
curve, which its solid holds. It is the pair's section (below, 2026-12-27). `SectionSource::OfChord` goes when its other callers do: two
cones through one apex, a plane and a cone held off the value, and a door whose
table is empty.

**Done** when the 27 circles join by their statement.

## 2026-12-27: the germs along an edge ride the held section

It is the pair's own section, wherever the value lists it in closed form.
`germ_branch` mints it along a conic edge as it does inside a face, and both
operands' chords take it. The edge's own curve was tried for those pairs and is
not the way
(`a-later-operations-section-is-a-new-statement-of-a-curve-the-body-holds`). A
pair whose section is only marched keeps the edge's curve, on the edge-plane lane
(`a-marched-pairs-section-does-not-hold-the-edge-that-lies-on-it`).

What is left: the 27 circles have not been counted again, and
`SectionSource::OfChord` stays for its other callers named above (two cones
through one apex, a plane and a cone held off the value, and a door whose table
is empty) and for the edge-plane lane.
