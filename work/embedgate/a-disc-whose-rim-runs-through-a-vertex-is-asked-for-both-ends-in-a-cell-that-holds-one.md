---
id: a-disc-whose-rim-runs-through-a-vertex-is-asked-for-both-ends-in-a-cell-that-holds-one
kind: issue
title: A disc whose rim runs through a shared vertex is asked for both ends' facts in a cell that holds one end, and the other end has no separator
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
---

## Finding

A boss of radius 0.3 stands over a hole of radius 0.1 that touches its rim from inside at one vertex, both rims stored as two arcs. The disc of the boss's foot over the hole and each half of the boss's wall share that vertex alone. The question refuses the pair: `Uncertified { shared: Vertex(_), arm: Departure }`. The body is valid: the disc's rim bends inward by 10 a metre and the wall by 3.3.

Traced on the edge-ends change with PR 10468 merged locally, at 1e-9, on the two-arc poses of `sweep::all a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`, "tangent inside, vertices there", ∪ in both orders, through and pocketed. The walk cuts the disc at the vertex's row, so each small cell holds one arc of the rim. In every one of them the disc is presented as a curve read on past the vertex (`Zero::Curve`, `past` the vertex, `run: None`), and both arcs' ends are asked for a fact, because `Tangent::toward` is `None` for a curve. A half of the wall has a rim along one of the two ends alone, so the other end has no fact.

- **The cell on the wall's own side.** The end in it is tied to the wall's rim. The end asked in vain is not in the cell.
- **The cell on the other side.** No fact is owed there, and no separator reads the pair. One exists: the wall lies in `y ≥ 0` and the disc's cell in `y ≤ 0`, and a plane through the vertex leaning between them has each strictly on its own side. The disc is presented by its curve, not as the corner its cell's cut makes with it, so no such plane is tried.

`a_boss_over_a_hole_tangent_to_it_turned` and `a_crescents_bodies_read_right_and_pinch_at_one_vertex_pair` refuse on their two-arc poses at 1e-9 and 1e-12 with the same words, and were not traced. At 1e-6 all three spend the whole pair budget first (`Budget { Pairs }`), 350 to 380 s each.

## Next

1. Where the curve is read by one arc alone (`run: None`), name the way that arc leaves in `Tangent::toward`. This is sound only if the cell's part holds nothing of the other arc: say what guarantees that.
2. Present the disc's part, where the cell is cut at the vertex, as a corner between the cut and the arc's tangent, so that a plane through the vertex can part it.

Must refuse: the disc's rim bent out past the wall on either side; the disc's cell one rounding past the vertex's row.

## Behind it

With these refusals passed over, the same test stops at "tangent inside, the boss's at 1, one segment, pocket: A ∪ B": the body builds at its closed form and passes tier 2, tier 3′ and the certificate, but its union with a far brick refuses (`operand=false`). Not traced.

## Closed (2026-12-24)

The face is cut at the vertex, not the cell: along the curve's own column there, each half over one arc of the rim (`injective::halves_part`). The half over a tied arc is read by the curve and held to that arc's fact alone; the other half is read as the cut corner's quadrant and parted by a plane (`cut_corner`, shared with `present_cut_corner`). So both of the cells above are read, and it does not matter where the walk cuts.

The first refusal behind it, `operand=false`, is `a-vertex-tied-inside-an-edge-or-a-face-keeps-no-tie-with-it`, which lists what each of the three boss tests still needs.
