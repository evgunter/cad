---
id: a-whole-corner-and-a-run-on-rim-hold-place-and-depth-within-epsilon-each
kind: issue
title: A corner not cut, and a rim run on through a vertex, may stand ε off the other face's carrier and dip ε past it as well
status: closed
opened: 2026-12-28
priority: P1
closed: 2026-12-28
---

## Finding

The question reads a face tangent to another's carrier at a vertex the two share alone at order two (`tangent_at`, `crates/topo/src/injective.rs`), and concedes two things: how far the face's corner stands off the carrier, and how deep it dips past it before its bend carries it off. A corner cut in two holds them in one ε together, and so does a face against the cylinder of the other's rim (`one_epsilon`). Two readers hold each within ε on its own:

- `tangent_side` of a face's own presentation (`Part::Whole`), as `first_order` asks it;
- `halves_part`, of a rim run on through the vertex (`Part::Half`).

So such a pair may cross by up to 2 ε, where `crates/topo/README.md` gives a pair one distance within ε. Read from the code by PR 12034's author, and ruled a defect by the program's orchestrator. **No pair is planted yet**: the first step is one certified at 0.95 ε off and 0.95 ε deep in each of the two readers. In the fixture of `a_line_and_an_arc_through_a_vertex_are_parted_in_the_half_over_each` that takes edges about `1e-4` m long, since on longer ones a slope steep enough to dip that far is decided off tangent.

## Fixed

`tangent_at` hands back one number, a part's own place past the surface at the vertex with its dip from there, and reads nothing where the two are not within ε together (`one_epsilon`). So every reading off it holds the sum: a corner, whole or cut; a rim run on, whole or by halves; and a face against the cylinder of the other's rim, where the rim's own distance is added. A part that starts on its own side of the surface is owed nothing for its place.

`a_line_and_an_arc_through_a_vertex_are_parted_in_the_half_over_each` plants 0.6 ε beside 0.6 ε in a cut corner, half a rim and a whole rim, and `a_tangent_side_concedes_its_depth_within_the_band` in a corner.
