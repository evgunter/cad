---
id: three-readings-concede-a-depth-beside-the-gap-they-allow
kind: issue
title: Three readings, and the gap at a presented corner, hold one distance to ε beside another at the same point
status: open
opened: 2026-12-28
priority: P1
---

## Finding

`crates/topo/README.md` ("A side is read at the order of contact") gives a pair one distance within ε. PR 12028 adds the depth to the shared cell's own error wherever a side or a corner is read off a separator (`beside_contact_and`). Three readings still hold the two apart, each to one ε, so each may concede up to 2 ε at one place:

| Reading | The gap | The depth | Asked at 0.95 ε of each |
|---|---|---|---|
| `Quadric::parts` (`crates/topo/src/injective/quadric.rs`), between two spline faces | The two faces' heights off the quadric on the edge, summed | The two faces' depths, summed | Parted. The row `quadric::rows::a_pair_is_conceded_one_eps_however_its_faces_share_it` holds such a pair, its two walls 1.9 ε past each other |
| `lens_bends` (`crates/topo/src/injective.rs`), a lens's or a horn's curve beside its straight side | How far the curve's end is from the vertex, on the straight side (`one_vertex`) | How deep the curve crosses the straight side beside the vertex | Yes to each. The gap is no argument of `lens_bends` |
| `bends_onto_face` (the same file), a corner's other edge beside the read edge's continuation | The gap between the two edges' ends at the vertex (`on_vertex`) | How deep the other edge crosses that continuation | Yes to each. The gap is no argument of `bends_onto_face`, and the module docs say that it is "not summed with it" |

**The same gap, beside a zero read by its value.** The PR 10438 lane read off the code (2026-12-28) that the second and third readings are two of a class. A presented corner admits the gap between its two edges' ends within ε, and the side or curve beside it is then read zero on a separator within ε again:

- **The gap** (`on_vertex`, `one_vertex`): `present_walls`, `leaving_edge`, `leaves_curve_as`, `curve_onward`, `leaves_line`, `lens_leaves`, `graph_read` (the fold-back's strip), `present_cut_on_an_edge`, `chord_on`.
- **The zero**: `sign_on`, by `side_on` and by `slid_from` at a corner; `Curved::run_zero`; `curving`.

So a face's corner may stand 2 ε past the separator. The review of PR 10438 showed one such certificate for that PR's new reading, a corner 1.9 ε past the other surface, and the lane sums the two there. The reflex-corner lane measured one of the older ones on 796708a3fed: two corners at a vertex that the pair shares alone, each with a curved edge whose start `leaves_line` admits off the vertex. Two sectors of one plane, their arcs 0.8, 0.5 or 0.3 rad apart and each moved toward the other, are certified at 0.4, 0.6 and 0.9 ε each and refused at 1.1 ε each. No body is known that has it, and none was run for the rest. `one_spread` sums the two faces' images and not this gap.

The second and third drop a strip of the face that is presented, where the first certifies a pair: the strip goes unread and a crossing in it is not found. Found by the review of PR 12028. **No body is known that has both at once.**

## Next

Hand each reading the gap it allows, and decide the sum, as `beside_contact_and` does; for the gap at a presented corner, as PR 10438 does (`edges_on_its_surface`), where the zero is read. The quadric's row then turns over: 0.95 ε of each refuses.
