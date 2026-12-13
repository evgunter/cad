---
id: a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path
kind: issue
title: A plane face's cell holding a vertex where a line meets an arc has no part on the distance path, so it is read whole against a partner across crossing carriers and the pair halves to the depth floor
status: closed
opened: 2026-12-10
closed: 2026-12-12
priority: P1
cost: M
refs: [a-plane-corner-is-read-whatever-the-pair-shares]
---


## Finding

From the trace of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10; `embedwalk/plane-corner-probe-trace`, MEASUREMENT ONLY,
probe run 48553583303: the gate's ask logged and passed on main
`1d2cc6898b` plus that row's fix, each distance-path pair split at depth
24 or at the floor logged with both cells, their `Local` and the part
read).

`injective::plane_part_corners` reads a plane cell's part by
`present_plane` with no near edge or vertex. A cell holding a vertex
where a line edge meets a curved one tangentially (a fillet's
junction) is presented by none of the corner readings there, so the
part is `None` and `parted_on_faces` (`crates/topo/src/clearance.rs`)
reads the whole cell. Its partner, a cell of a face across the line's
carrier that does not hold the vertex, is beside it, so `Near` is empty
and the pair takes the distance path, where nothing parts the whole
cell from the partner.

- `sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_turned`,
  `6v3`/`12v5` at the floor (depth 39): `6v3`'s cell
  `u ∈ [0.79980, 0.80078]`, `v ∈ [0.99902, 1]` holds `26v1` (the line
  `y = 1`), `30v3` (the arc `r = 0.2` about `(0.8, 0.8)`, tangent to it)
  and their vertex `17v1` at `(0.8, 1)`: read whole. `12v5`'s cell is
  inside its face (`Local` empty), and in model space its enclosure
  starts where `6v3`'s ends, at `x = 0.80078`. The face `6v3` there is
  `(x − 0.8)² / 0.4` below `12v5`'s plane, about `1.5e-6`, which the
  whole cell does not see. The same ask at rest builds past its
  distance path (that row's fix); turned it refuses `Budget(Depth)` on
  `5v1`/`12v5`, `5v3`/`12v5` and `6v3`/`12v5`, two asks each.
- `sweep` `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`,
  `2v1`/`5v1` at the floor: `2v1`'s cell `u ∈ [0, 0.00915]`,
  `v ∈ [−0.5, −0.49448]` holds `4v1`, `14v3` and the vertex `13v1`,
  read whole; `5v1`'s holds one edge, read as one piece. Whether `14v3`
  is the fillet's arc (the test's L has its reflex corner at the
  fillet's far end) is not read. `4v1`/`8v3` and `6v1`/`8v3` refuse the
  same way, `8v3`'s cell holding the vertex `12v1` and two edges.

`a_box_along_an_inflection_ruling` still refuses `Budget(Depth)` on 26
asks after that row's fix and is not traced; it has its own row,
`work/embedwalk/the-inflection-ruling-box-refuses-budget-on-26-asks-untraced.md`.

## What a fix needs

A part for such a cell: the region on the line's face side and the
curve's, read through the corner as the curve readings read it
(`present_curved` through a `Corner`), or the cell clipped to the face
side of the line's carrier where the curve is decided onto that side.
Not designed here.

## Measured on the inflection ruling (2026-12-10, EMBEDWALK lane junction-trace)

Measured on `embedwalk/junction-trace-probe` (MEASUREMENT ONLY): main
`2ec87308a4` with the gate's ask logged and passed. The distance-path
pairs are logged at depth 24 and at the floor, giving both cells, the
kind of each edge (`L`/`C`), their `Local` and the part read. Only asks
that refuse are kept. Hosted probe run 48581642102.

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling`
refuses `Budget(Depth)` on 26 asks. In 22 of them, all Plane/Plane,
this row's cell is one side of the floor pair. It holds a line and an
arc meeting at their vertex, read whole. Its partner is a cell of the
box's face `y = 1`, inside its face or
holding one line, and also read whole. Ten of the 22 are at rest:
`2v1`/`14v1`, `2v1`/`9v5`, `2v1`/`16v1`, `5v1`/`10v5`, `9v3`/`10v3`.
The other 12 are turned: `2v1`/`14v1`, `11v7`/`12v3`, `5v3`/`12v3`,
`5v1`/`8v5`, `5v1`/`10v5`, `9v3`/`10v3`. Each pair has two asks.

At rest, the line–arc cell of `2v1` spans `u ∈ [0.79883, 0.80078]` and
holds `4v1` (C), `30v1` (L) and `16v1`. `14v1`'s cell starts at
`x = 0.80078`, as in this row's turned witness. On `5v1`/`10v5` at rest the
partner `5v1` holds one line (`18v3`) and is also read whole. Why it
is read whole is not traced. The other 4 of the 26 are a curved face
read whole
(`work/embedwalk/the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked.md`).

Re-banded P2 → P1: the P1 row
`the-inflection-ruling-box-refuses-budget-on-26-asks-untraced` is parked
on it.

Past the distance path, what these pairs meet is not measured. The same
vertices refuse `Departure` on that test's other asks, and at rest on
`a_box_along_the_junction_at_rest`
(`an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator`,
`a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`).

## The design fork's outcome (2026-12-12, EMBEDCORNER orchestrator)

Three designers weighed this row together with its two siblings (`analysis/design-fork/a-line-arc-junction-on-a-plane`) and agreed on the following.

**Row 3** (`an-arc-leaving-…-parted-by-no-separator`): its premise is wrong. Read from its shared line, face A is signed at first order by the partner's plane. Measured by one designer: EMBED's `embed/corner-order-up` (`9485774b7`) plus main turns all 44 of its asks `Embedded`. On today's main those asks read `Crosses`: P0 `valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`. It closes when EMBED's unit lands.

**Row 2** (`…-presented-by-no-reading-on-the-departure-path`):
- horns at a shared line → unit `a-plane-horn-at-one-tied-end-is-read-from-its-line`;
- a vertex shared alone → unit `a-plane-corner-is-read-whatever-the-pair-shares`.

Forms 2 and 3 meet a question for Ev once presented: an edge leaving a vertex tangent into another face's corner, and whether tier 3 keeps that as a fact. It goes to Ev after `embedcorner/crosses-trace` traces the 20 Plane/Cylinder `Crosses` at d ≈ 2.28e-10.

**Row 1** (`…-read-whole-on-the-distance-path`): stale on main. Neither box witness refuses on a budget now. `join2_r1_probes` is re-measured in `a-plane-corner-is-read-whatever-the-pair-shares`'s lane.

## Re-measured, and closed (2026-12-12, EMBEDCORNER lane corner-unshared)

Measured locally on `embedcorner/corner-unshared-probe` (MEASUREMENT ONLY), with EMBEDWALK's gate log cherry-picked onto EMBED's `embed/corner-order-up` (`42d8d1c18d`, the base) and onto the unit `a-plane-corner-is-read-whatever-the-pair-shares` stacked on it (the head), at the default ε.

**Nothing refuses here on either side.** No Budget refusal in the witnesses is this row's:
- `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`: 213 asks. It refuses no `Budget` on the base or the head: 177 Embedded, 2 Crosses (`9v1/10v1`, Plane/Cylinder), 18 `Departure` at an edge and 16 at a vertex, the same ask for ask on both.
- `a_box_along_the_junction_turned`: 10 `Budget(Depth)` asks. `a_box_along_the_junction_at_rest`: 12. All are Plane/Cylinder pairs. A per-ask counter of the unit's readings shows none of them reads a line corner the pair does not share.
- The witnesses named above (`6v3/12v5` turned; `2v1/5v1`, `4v1/8v3`, `6v1/8v3` on `join2_r1`) refuse on neither side.

**The unit gives this cell its part.** A plane cell holding a line, an arc and their vertex with nothing shared is now presented. It is read from the line, the arc decided onto the line's face side at its order of contact, with no zero (`OnShared::Nothing`). `plane_part_corners` then cuts it to the line's face side.

The distance path reads it:
| test | asks | parts read | refused |
|---|---:|---:|---:|
| `join2_r1` | 213 | 128 | 586 |
| inflection ruling | 454 | 82 | 1280 |
| at rest | 352 | 32 | 0 |
| turned | 352 | 32 | 0 |

No verdict moved: the 1,371 asks across the four tests are identical, ask for ask.

**Left open.** Cutting the part by the arc as well (the meet of the edges' face sides) waits for a measured witness, as the unit's row says. None is known.

**The refused line reads, by cause (2026-12-13, PR 9076's fix pass).** The unit's counters show the line reading refusing far more than it reads. Broken down on `embedcorner/corner-unshared-probe` (MEASUREMENT ONLY), the refusals fall into these classes:
- a horn, the arc leaving along the line's own ray (PR 9069's reading);
- a reflex corner, the curve falling off the line at first order;
- a cell too large to hold the curve's rise over its reach;
- 8 bend-away straight corners (`a-straight-corner-bending-off-its-lines-face-side-is-read-by-nothing-where-the-line-is-unshared`);
- 4 far corners.

**None is this row's geometry**: a straight angle whose arc bends onto the line's face side and is not held at order two refuses 0 times. The closure stands.
