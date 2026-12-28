---
id: an-offset-and-a-blend-state-one-curve-once-for-each-edge
kind: issue
title: An offset and a blend state one curve once for each edge on it, so a join of the two walks
status: open
opened: 2026-12-25
priority: P2
---


Two edges on one curve join by the statement they share
(`geom_brep::StatedCurve`), without a measurement. Where a door states the curve
once for each edge, the join walks one edge onto the other
(`crates/topo/src/boolean/edge_join.rs`, `runs_on`) and reads its stations. It
does so at every scalar alike, so a box's record is its witness's, but a box
wide against the band can leave a station undecided, and the operation then
refuses. The walk also costs time.

Of the joins of sweep's fast suite that walk two edges of equal numbers:

| joins | what states the curve twice |
|---|---|
| 15 circles, 1 line | an axial offset mints each edge's new curve on its own (`offset_axial::mint_carrier`) |
| 6 circles | a blend's contact arcs (`sweep`'s `blend::surgery::attach_contact`) |

In editor-core's fast suite three joins are of the second kind
(`edit_bore_two_rims`). The other offset doors (`offset_together`,
`replace_face`) also move each edge's curve on its own, and no join in those
suites met one (read). The Boolean's chords are
`a-boolean-reads-a-plane-pairs-section-once-for-each-chord`.

**What to build.** One image for each statement that the door moves, as a rigid
motion has (`geom_brep::Restated`).

**Done** when the 22 join by their statement.
