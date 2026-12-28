---
id: a-cut-corners-curved-half-is-not-read-off-the-other-faces-carrier
kind: issue
title: A pocket whose top falls along an arc beside an inflection ruling is refused, the arc's half of its corner being read off no carrier
status: open
opened: 2026-12-28
priority: P1
---

## Finding

A plane face's straight corner of two edges, at a vertex the pair shares alone, is cut in two, and a half may be read off the other face's carrier (`cut_apart`, `part_or_stand_aside`, `crates/topo/src/injective.rs`). That reads a half whose own edge is a **line**. Where the other face lies along an **arc's** end, the pair is refused, though tier 3 keeps the fact of the arc.

The arc's half is a quadrant whose axis leans past the arc's tangent, so that the quadrant holds the arc (`LEANS`). The tangent lies in the other face's surface, so part of the quadrant is on that surface's far side in every cell, and the carrier signs no cell of it.

It is fail-closed: no body is certified wrongly. Both reviews of PR 12034 built a valid body it refuses.

## The body

- **`A`**: the square `[-1, 1]²` whose `(+, +)` corner runs a convex arc of radius 0.2 into `(0.8, 1)` and a hollow one of radius 0.2 on to `(0.6, 1.2)`, extruded over `z` in `[0, 1]`.
- **`C`**: a prism over `z` in `[0.25, 0.75]` whose top is `y = 1` for `x > 0.8` and falls, for `x < 0.8`, along a quarter arc tangent there. Its other sides are `y = 0.3`, `x = 1.5` and `x = 0.8 - ρ`.

`A ∖ C` refuses `Uncertified`, `Departure`, at the end of the ruling `x = 0.8`, `y = 1`: the pocket's floor or roof against the hollow wall. The reviews ran it at `ρ = 0.4`, `0.3` and `0.15`, at rest and turned, for the blind pocket and for `z` in `[0, 0.5]`. The other five operations build at their closed-form volumes. The pocket falls away from the wall on both sides of the ruling, so the two touch along it alone, as the box's pocket does.

**A round tool is the same pair.** A cylinder tangent to the walls at the ruling, `C` a disc of radius `ρ` about `(0.8, 1 - ρ)` over the same `z`, refuses `A ∖ C` at `ρ = 0.3`, `0.4` and `0.45`. Traced beside the arc tool at the same `ρ`: the one finding is the pocket's floor or roof against the hollow wall at the ruling's end, `Departure`; the floor's corner is cut in two; a plane parts the half on the convex arc's side; and the half on the tool's arc is parted by no plane and read off no carrier. The reviewer who built it saw it refuse at `ρ = 0.3` too. So one cure serves both.

## Fix

Read the arc on past the vertex by its own form, as `rim_read_on` does for a corner under a straight angle and `halves_part` for a rim that is one conic, and take it for the arc's half alone. `rim_read_on` stands down here because the other edge is tangent to the arc read on, and not decided on the face's side of it. The half's place and depth are then one ε, as the line's half's are (`one_epsilon`).

## Done when

- `crates/sweep/tests/an_edge_into_a_corner_is_kept_as_a_fact.rs`, `a_tool_whose_top_falls_along_an_arc_is_refused_at_the_arcs_half` turns, and asks for the body.
- `presentation_rows::a_line_and_an_arc_through_a_vertex_are_parted_in_the_half_over_each`: "over the arc, its own fact" certifies at each turn, and a wall into the arc's half still refuses.
- `a_half_off_the_carrier_does_not_answer_for_the_other`: the wall of radius 0.33 certifies, and the wider two still refuse.
