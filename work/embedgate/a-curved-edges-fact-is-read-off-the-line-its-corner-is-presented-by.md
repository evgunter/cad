---
id: a-curved-edges-fact-is-read-off-the-line-its-corner-is-presented-by
kind: issue
title: A rim's fact into a corner is read off the line its corner is presented by, so valid caps refuse naming the wrong cause
status: closed
opened: 2026-12-28
priority: P1
closed: 2026-12-28
---

## Finding

`into_corner_apart` (`crates/topo/src/injective.rs`, PR 11495) reads a plane face off another face's carrier, held to the side tier 3 kept of one of its edges (`topo::IntoCorner`). It reads the bend along a side of the rectangle that the face's corner is presented as. Where that edge is a line, the side is the edge. Where it is a curve, the side is an axis that leans back off the edge's tangent by a sixteenth, so that the rectangle holds the curve (`LEANS`), and the bend read is the leaned line's.

`sweep::all sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses` shows it. In `B ∖ A` the inner rod's cap, a disc of radius 1, stands in the outer rod's wall of radius 2 and touches it at a vertex. Tier 3 keeps the rim's side, into the wall's material, which is right. The side read runs along `(0.125, -2, 0)`, where the rim leaves along `(0, -1, 0)`. Against that line the wall bends the other way, so the pair refused `TangentContact { failed: AgainstTheParting, radius: 2.0078 }`, at the first of the test's nine tilts as traced and at all nine as reported. That refusal is final, and it names a crossing bend on a valid body.

Nothing was accepted wrongly: the bodies refused `Uncertified`, `Departure` before.

## Fix

The arm reads the fact only of an edge its face presents as itself, a line (`presented_as_itself`). No certificate is lost by it: the leaned line leaves the carrier at first order in every cell, so the arm could only refuse such a pair. The nine read `Uncertified`, `Departure` again.

A curve's fact is for an arm that reads the curve. The gate's branch has two, `rim_read_on` (PR 10402) and `halves_part` (PR 10640); neither reads a rectangle's side, and each holds the curve itself to the fact.
