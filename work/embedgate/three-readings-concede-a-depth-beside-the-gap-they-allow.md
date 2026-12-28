---
id: three-readings-concede-a-depth-beside-the-gap-they-allow
kind: issue
title: Three readings hold a second-order depth to one ε beside a gap held to another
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

The second and third drop a strip of the face that is presented, where the first certifies a pair: the strip goes unread and a crossing in it is not found. Found by the review of PR 12028. **No body is known that has both at once.**

## Next

Hand each reading the gap it allows, and decide the sum, as `beside_contact_and` does. The quadric's row then turns over: 0.95 ε of each refuses.
