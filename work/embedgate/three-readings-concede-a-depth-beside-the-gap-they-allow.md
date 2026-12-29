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

So a face's corner may stand 2 ε past the separator. The review of PR 10438 showed one such certificate for that PR's new reading, a corner 1.9 ε past the other surface, and the lane sums the two there. The reflex-corner lane measured one of the older ones on 796708a3fed: two corners at a vertex that the pair shares alone, each with a curved edge whose start `leaves_line` admits off the vertex. Two sectors of one plane, their arcs 0.8, 0.5 or 0.3 rad apart and each moved toward the other, are certified at 0.4, 0.6 and 0.9 ε each and refused at 1.1 ε each. None was run for the rest.

**A whole body is certified 1.9 ε past itself so** (measured 2026-12-28, ε 1e-9, `f64`). A slab 4 by 4 by 1, its top cut in two faces `F` and `G` by a trench and a ridge, each running in from one side of the slab to a tip, the two tips at one point `V`. `F` and `G` share `V` alone. The trench's walls are cylinders and the ridge's planes, so each of `F` and `G` has one line and one arc at `V`. Only the arcs in the top are moved, each toward the other face, and tier 3 passes the body:

| Each arc moved | `F` and `G` past each other | Main at 0501866b37a | PR 12028 |
|---|---|---|---|
| 0.45 ε | 0.9 ε | Embedded | Embedded |
| 0.95 ε | 1.9 ε | Embedded, the whole body | Embedded, the whole body |

It is so for tips 0.3, 0.6 and 1.0 half wide where they reach the slab's side, with arcs bent either way. With the ridge's walls cylinders too, so that each corner is two arcs, main says the same and PR 12028 refuses the pair at 0.7 ε each and more. The difference is where a corner is taken to stand: a corner of two curves at the first curve's own end (`present_curves_corner`), whose value carries the slip, and a corner of a line and a curve at the line's end (`present_vertex_corner`), whose value does not. The curve's end is then asked only whether it is within ε of that point (`leaves_line`, by `on_vertex`). So the gap was in no sum.

The second and third drop a strip of the face that is presented, where the first certifies a pair: the strip goes unread and a crossing in it is not found. Found by the review of PR 12028. **No body is known that has both at once, for those two.**

**Fixed for that body** (2026-12-29): each face's image at a shared vertex is read over where all of its edges end there (`EdgeEnds` in `crates/topo/src/injective.rs`). Every slab above is refused at 0.95 ε each and embedded at 0.45, and a vertex stored 0.95 ε off the point where all the edges end is embedded (`corner_gap_rows`).

**Every arm that signs a corner, and whether it asks:**

| Arm | Asks where the edges end |
|---|---|
| Two pieces under one separator (`one_spread`) | Yes, in the pair's spread, at the vertices the separator passes through |
| A face off its partner's own surface (`first_order`) | Yes. The reflex-corner lane's pair, 1.37 ε past each other under either plane, was certified without it (`a_face_off_its_partners_own_plane_is_held_over_where_its_edges_end`) |
| An edge into the partner's corner (`beside_into_corner`) | Yes, with the depth. No row shows that `into_corner_apart` hands the ends on |
| The tie (`tied_parted`) | Yes, off its plane and along the parting |
| A contact at order two (`contact_depth`, `corner_depth`) | No, and it need not: the face is tangent to the separator there, so an end ε away on the face is off the separator by ε times a sine whose depth is within ε |
| A pair whose image has no value under the separator, as under a curved edge's graph | No (`a-shared-cells-error-with-no-value-read-is-conceded-once-for-each-face`) |
| The quadric between two spline faces | No |
| A node's pencil, `pencil` and `arc_pencil` | No. It holds the residual of the two surfaces to ε over the cell, and reads nothing of where the arcs end. No body was built |

## Next

- **`lens_bends`** needs the gap that `lens_leaves` allows, handed on with each end it reads, and `beside_contact_and` in place of `beside_contact`.
- **`bends_onto_face`** has five callers, each with a gap of its own from `on_vertex`. It needs that gap as an argument, in metres, added to the depth before it is decided.
- **The pencil**: find whether an arc's end off the node adds to its residual, and a body that has both.
- **The quadric** needs its heights and its depths decided as one sum. Its row then turns over: 0.95 ε of each refuses.

No body is known for the first two. A lens's needs edges of about 1.4e-4 m at ε 1e-9, read off the code; a corner's depth is a rounding on point data, so only a wide family could have one.
