---
id: the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc
kind: issue
title: The question refuses Departure at a tied point where a line edge crosses a rim circle: the shared-vertex departure has no separator through a line and an arc
status: open
opened: 2026-12-17
priority: P1
---

## Finding

With the circle cut (`embedgate/circle-cut`), a line edge crossing a drum's rim circle square to it, at a point inside both, is tied and cut on all four faces (`record_ties::crossing_wedge`: the unit drum and a wedge whose edge runs `(0, −1.5 + u, 0.5 + u)` through `(0, −1, 1)`, its material about `(0, −1, 1)` off it). The body is valid: the drum and the wedge meet at that point alone, and part at first order.

The question refuses it: `Refused(Uncertified { a: 3v1, b: 5v1, shared: Vertex(<the meeting's key>), arm: Departure })`. The faces are the drum's top (a plane, whose rim at the point is two arc pieces) and a wedge face (whose rim there is two line pieces).

**A separator exists.** It is the plane through the point spanned by the wedge's line and the circle's tangent `x`, normal `(0, −1, 1)`. The top lies on one side, `n·Δ = −x²/2 < 0` off the point, and the wedge face on the other.

**The departure does not build it.** At a shared vertex, `injective::planes_through` (`crates/topo/src/injective.rs:21072`) builds a plane through two line edges (`n = d × e`), or a conic's own plane (`conic`). It has no case for a line and an arc through the vertex. A plane through the line and the arc's tangent would list the line and the vertex, and the arc leaves it only to second order, which `sign_on` must be shown to read at the vertex.

## Next

Spec a line-and-arc arm for `planes_through` at a shared vertex: the plane through the line and the arc's tangent there, listing the line's piece and the vertex, with the arc's second-order departure read by the arc's curvature. Then pin `crossing_wedge` `Embedded` (`record_ties::a_line_crossing_a_drums_rim_is_cut_there_and_refused_typed_at_the_shared_vertex`, where it is the known refusal today).

## Diagnosis (2026-12-22, at gate tip `9053a00a6d`; no fix built)

Branch `embedgate/line-and-arc`. Probe rows: `crates/topo/src/record_ties/line_and_arc.rs`, ignored. Prototype: `probes/line-and-arc/prototype.patch`, throwaway.

**It still reproduces**, at the default ε, 1e-6 and 1e-12, alike:

`Refused(Uncertified { a: 3v1, b: 5v1, shared: Vertex(2147483648v1), arm: Departure })`

PR 9757 does not reach it: that change reads a sphere's corner, and these faces are planes and a cylinder.

### Cause

Both faces are presented. No separator that is tried parts them. Logged at the vertex, for each of the four pairs:

| Face | Presented as |
|---|---|
| the drum's top (plane) | `Zero::Curve` on the rim, read on past the vertex |
| the drum's wall (cylinder) | `Zero::Through` on the rim |
| each wedge face | two pieces, each `Zero::Point`, one axis along the edge |

- **No plane is offered.** The pair shares a vertex alone, so `planes_through` (`crates/topo/src/injective.rs`) takes its `([], [])` arm. Only two `Zero::Point` corners get a plane chosen there to part them; anything else gets the plane across the two headings. The `conic` arm offers the rim's own plane and the sphere through the rim, and the wedge's edge crosses the first and is tangent to the second.
- **The right plane would not be read either.** `sign_on` asks order one everywhere. Its `Zero::Point` arm needs both axes to leave the separator, and one runs along the edge, in the plane. Its `Zero::Curve` and `Zero::Through` arms need the separator to hold the whole rim, and this plane meets it at the vertex alone.

**The plane is forced.** The drum's sector at the vertex holds both `±x` (the rim's tangent), and each wedge face's holds both directions of the edge. A plane with each on one side holds both lines. So order two along the rim cannot be avoided by a better plane.

### The fix

Two parts:
1. **`planes_through`**: at a vertex shared alone, where one face's rim there is a line and the other's an arc, the plane through the line and the arc's tangent, listing the line's pieces and the vertex.
2. **`sign_on`**: the arc's face read at order one across the rim and at order two along it (bend sign off its enclosure, and the depth decided within ε by `order_two::depth_within`), both to one side; and the line's face read by the one axis that leaves the plane, the other lying in it by construction.

The zero sets then meet at the vertex alone. The prototype does this, and it certifies the pinned wedge at every ε, in under 1 s against 3 s to a refusal.

**The second part is the reading PR 9753 approved** for the pinned joint's second kind: "order two along the tangent edge and order one across it". There the separator is a face's own surface; here it is a plane.

### What DESIGN licenses (main's text, `[topology.tiers]`)

- The separator: "A separator is the zero set of a function the proof chooses: a face's own surface, a plane, an edge's curve continued past its end."
- The order: "Orders one and two are read; a contact of order three or more is not."
- The kind of tangency: "**The proof's tangency.** A cell is tangent to a separator the proof chose, and shares its leaving ray with no other cell. … At the proof's tangency, where tier 3 holds no fact, the two readings are the only ones."

The sentence that refuses, "Where tier 3 has not read a tangency of the body, the question refuses, naming the vertex or edge and the reading tier 3 lacks", does **not** cover the pinned wedge: the rim leaves along `±x`, the edge along `±(0, 1, 1)`, and neither lies in the other face's corner. It **does** cover the slab below.

### Local, with one condition

My view: local. The separator, the order and the tangency are all in the text already.

**The strongest argument against.** The licence holds only where the rim shares its ray with no cell of the partner, and the question has to decide that itself, because tier 3 keeps no fact there. The only thing that decides it is the partner leaving the plane at order one. As a bare sign, that passes a slab leaning off the plane by 0.3 ε, which is the body's tangency as the band reads it. That is the hole PR 9753's second edit closed.

So the build must keep a magnitude on the partner's lean. Today that is `parts`. PR 8537 removes `parts`. **Measured:** with `parts` skipped, the prototype answers `Embedded` for the 0.3 ε slab. Tier 3′'s sides still refuse that body (`InBand`), so the gate as a whole would not pass it, but the question alone would.

### Must-refuse neighbours

All on the same rim point. "Today" is the question's answer at the default ε, with the meeting tied; the prototype gives the same answer on every row but the valid ones it certifies.

| Body | Valid? | Today | Prototype |
|---|---|---|---|
| the pinned wedge | yes | `Departure` | `Embedded` |
| a wedge whose edge crosses the rim at 1e-3 rad (the row holds it at 1e-2: at ε = 1e-6 tier 3′ ties no meeting this shallow, `EdgeMeetingUnread`) | yes | `Departure` | `Embedded` |
| a slab leaning 1e-2 off the plane | yes | `Departure` | `Embedded` |
| a slab with a face **in** the plane | undecidable until tier 3 reads an edge tangent to a face inside its corner | `Departure`, about 40 s | the same |
| that slab leaning off by 0.3 ε | in band | `Departure` | the same; `Embedded` with `parts` skipped |
| the slab leaning in by 1e-2 | no | `Crosses` | the same |
| an edge running into the drum | no | `Crosses` | the same |
| over a bore: a slab flat, or leaning off by 1e-2 or 1e-4 | no, the rim bends into it | `Crosses` | the same |
| over a bore: a wedge | **yes** | `Departure` | the same |

- **At ε = 1e-6** the shallow wedge and the flat slab refuse `Budget { Pairs { max_cell_pairs: 65536 } }` on the same face pair, after minutes, where the finer ε reach the depth floor.
- **An arc bending into the wedge is not invalid by itself.** The last row is a valid body: the two part at first order, and the rim's bend is second order. The plane cannot part it, and the bend check must refuse it. With that check skipped the prototype certifies this body on a false argument. No body here goes from crossing to certified with the check skipped, so the build owes a witness for it, or a unit row on the reading.
- **The bore's wedge needs a curved separator**, so this fix leaves it refused. Filed: `work/embedgate/a-line-crossing-a-bores-rim-at-a-tied-point-has-no-plane-that-parts-it.md`.
- **Order three was not built.** No tie brings one: `census::ties::cuttable` admits lines and circles only, and a circle's bend never vanishes. A spline rim through a real vertex could.

### Reach

- Frees: the known refusal in `record_ties::a_line_crossing_a_drums_rim_is_cut_there_and_refused_typed_at_the_shared_vertex`, which would pin `Embedded`.
- No other test found, searching `crates/` by the fixture's and the refusal's names only; the census lane's run is the real answer. The `face_face_touch` reds are tangent meetings, which are not tied at all.
- Not run: the rest of the suite with the prototype on.

### Overlap with `embedgate/pinned-two-face-pair`

That branch holds no source change yet, so this is read off its row's spec and PR 9753.

| Function | Here | There |
|---|---|---|
| `sign_on` | the `Curve`, `Through` and `Point` arms, under a plane | the same order-two reading, under a face's own surface |
| `planes_through` | the new plane | no change named |
| `tie_between`, `Curved::next`, `first_order`'s stuck exit | none | edited |
| `read_apart` / `parts` | must keep the magnitude | skipped in its prototypes |

**Build it after that branch, on its `sign_on` reading.** Built apart, there would be two copies of one reading. The one difference to carry across: there the reading answers to tier 3's tie; here there is no tie, and it must answer to the partner's lean instead.

## Ruling (orchestrator, 2026-12-22)

**Local, and it waits for `embedgate/pinned-two-face-pair`.** The condition above changes: the build does not rest on `parts`, and does not ask PR 8537 to keep it.

Before the order-two reading, ask DESIGN's own condition for the proof's tangency, that the cell "shares its leaving ray with no other cell": does the rim's ray stand decided off the partner's corner, and the line's ray off the drum face's? Decided off, the two readings are the licence. In band or on, refuse, naming the vertex and the reading tier 3 lacks. The 0.3 ε slab then refuses for that reason, whatever becomes of `parts`.

**The reading exists on that branch** (`de82a6ea16`, unfinished): `injective::tangent_edges` reads an edge's ray off the other face's surface at the vertex, levered at the pair's extent, and `unread_tangency` refuses `EngineRefusal::TangencyUnread { vertex, edge }`. A ray decided off the partner's surface is off its corner, which is all the pinned wedge needs, each way round.

What it does not give: a ray in the partner's plane but decided outside its corner. `inside_corner` tells that at `f64` only, to choose between refusing and splitting, and certifies nothing. The build leaves such a pair refused. **That is a limit: the body can be valid.**

The bend check still owes a witness that goes red without it, or a unit row.
