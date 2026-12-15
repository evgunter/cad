---
id: an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator
kind: issue
title: Where a plane face's shared line runs on tangent into an arc, the arc leaves the vertex into the partner plane's corner along its carrier, both faces are presented, and no first-order separator parts the pair, so it splits Departure to the depth floor
status: closed
opened: 2026-12-10
closed: 2026-12-14
priority: P1
cost: H
design: true
refs: [a-straight-angle-corner-of-one-face-is-read-one-order-up, a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair, a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path, a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving, the-fillet-junction-boxes-refuse-departure-at-the-shared-edge-once-parted-beside-it]
---

## Finding

Traced by EMBEDWALK's lane `embedwalk/junction-trace` (2026-12-10) on
`embedwalk/junction-trace-probe`, MEASUREMENT ONLY: main `2ec87308a4`
with the gate's ask logged and passed
(`embedwalk/budget-remeasure-instrument`'s hook) and, for every ask
that refuses, the near-path pairs at the floor with the exit
`injective::first_order` took, both presentations, and what each
carrier arm read of each piece. Hosted probe runs 48578821480 and
48581642102 (`sweep`, default ε).

**The shape.** `A` is a plane face whose boundary runs along a line `L`
and on, at the vertex `v`, into an arc tangent to `L` there (a
straight corner, the face on the arc's inner side). `B` is a plane
face across `L` from `A`, holding `L` as a shared edge, and its
carrier holds `L`'s line past `v`. `B` goes on past `v` there, so the
arc leaves `v` along a ray inside `B`'s corner at `v`. The two faces
meet only along `L`: past `v`, `A` stands off `B`'s plane by the arc's
sag, `κ s²/2`.

`A`'s cell at `v` is presented through the corner (`present_corner`,
`Zero::Curve` along the arc, `corner: true`). `B`'s is presented as a
two-line `Pair` (`present_plane`): a piece along `L` (`Zero::Side`)
and a piece off it (`Zero::Point(v)`). In `first_order`, `injective.rs`:
- **`A`'s carrier** signs `B`'s piece along `L` (`At`, parted) but not
  its piece off `L`. That piece holds the points of `B` on both sides
  of `A`'s plane past `v`, so no depth signs it.
- **`B`'s carrier** does not sign `A`'s corner piece: the arc leaves
  `v` tangent to it, so the rate at `v` encloses zero.
- `pieces_parted` (`planes_through`, `graphs_part`), the one shared
  vertex arm, `cusp` and `notch_apart` part nothing, and the pair
  takes the final `Split { Departure }` at every depth. At depth 40
  the walk refuses `Uncertified { arm: Departure }` naming `L`.

No plane through `L` parts the two faces. One through `L` vanishes on
`B` wholly or signs `B` both ways past `v`. Tier 3 keeps no tie at `v`
on either face, so `tied_apart` (vertex alone) has nothing to read.
This is the second bullet of
`a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`: "an
edge leaving a vertex tangent into another face's corner", which says
that no measured body reaches it. These bodies reach it.

## Witnesses

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`:
12 of the 36 asks that refuse, all `Uncertified { arm: Departure }`
at the edge, at depth 40. Every one has the shape above, and the edge
is a `Crease(Convex)`:

| `A` / `B` | asks | `v` |
|---|---:|---|
| `6v3` / `12v5` | 2 | `17v1` |
| `5v1` / `12v5` | 2 | `17v1` |
| `4v1` / `12v5` | 2 | `15v1` |
| `3v3` / `10v3` | 2 | `17v1` |
| `5v3` / `12v5` | 2 | `18v1` |
| `4v1` / `6v3` | 2 | `20v1` |

For example, take ask 159 (the 159th of the test's 352). `6v3` is
`z = 0`; its cell is `u ∈ [0.79980, 0.80029]`, `v ∈ [0.99902, 1]` and
holds `26v1` (the line `y = 1` to `(0.8, 1)`), `30v3` (the arc
`r = 0.2` about `(0.8, 0.8)`) and `17v1` at `(0.8, 1, 0)`. `12v5` is
`y = 1`, an L notched at `x ∈ [0.5, 0.8]`, `z ∈ [0, 1]`. Its cell
spans `z ∈ [−4.9e-4, 2.4e-4]` and holds `26v1`, the ruling `22v3`
and `17v1`.

`sweep` `…::a_box_along_an_inflection_ruling`: 6 asks of the same
shape (`11v7`/`12v3`, `5v1`/`8v5`, `5v3`/`12v3`, two each, at rest).

`a_box_along_the_junction_turned`'s 6 `Budget` asks
(`a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path`)
are the same face pairs on the distance path. Once that row parts
them there, they likely meet this. That is predicted, not measured.

## What a fix needs

Not designed here. The parting past `v` is second order (the arc's
curvature against `B`'s plane). Candidates:
- the second bullet's own shape: read the arc leaving `v` against
  `B`'s carrier one order down (`geom_brep::enters_material_order2`);
- a split of `B`'s piece off `L` at `A`'s plane, each half then signed
  by a carrier.

Which is right, and whether tier 3 should keep a fact at such a `v`, is
the design question.


## The design fork's outcome (2026-12-12, EMBEDCORNER orchestrator)

Three designers weighed this row together with its two siblings (`analysis/design-fork/a-line-arc-junction-on-a-plane`) and agreed on the following.

**Row 3** (`an-arc-leaving-…-parted-by-no-separator`): its premise is wrong. Read from its shared line, face A is signed at first order by the partner's plane. Measured by one designer: EMBED's `embed/corner-order-up` (`9485774b7`) plus main turns all 44 of its asks `Embedded`. On today's main those asks read `Crosses`: P0 `valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`. It closes when EMBED's unit lands.

**Row 2** (`…-presented-by-no-reading-on-the-departure-path`):
- horns at a shared line → unit `a-plane-horn-at-one-tied-end-is-read-from-its-line`;
- a vertex shared alone → unit `a-plane-corner-is-read-whatever-the-pair-shares`.

Forms 2 and 3 meet a question for Ev once presented: an edge leaving a vertex tangent into another face's corner, and whether tier 3 keeps that as a fact. It goes to Ev after `embedcorner/crosses-trace` traces the 20 Plane/Cylinder `Crosses` at d ≈ 2.28e-10.

**Row 1** (`…-read-whole-on-the-distance-path`): stale on main. Neither box witness refuses on a budget now. `join2_r1_probes` is re-measured in `a-plane-corner-is-read-whatever-the-pair-shares`'s lane.

## Its trigger fired (2026-12-14, EMBED orchestrator)

`embed/corner-order-up` merged as PR 9110, so this row is no longer parked. The outcome above expects its 44 asks to read `Embedded` on main now; re-measuring them there and closing the row is EMBEDCORNER's.

## Closed (2026-12-14, EMBEDCORNER lane corner-unshared)

Measured locally on main `0d6a635923` (PR 9076's merge; it holds EMBED's PR 9110 and EMBEDCORNER's PRs 9069 and 9076), with EMBEDWALK's gate-log instrument (`c35a079c5`, `e8fce50e3`, `d134adc17`) cherry-picked on. The run is MEASUREMENT ONLY, on the unpushed probe branch `embedcorner/remeasure-probe`, at the default ε. Asks are compared position by position with EMBED's `embed/corner-order-up` (`42d8d1c18d`) under the same instrument, as PR 9076 measured it.

| test | asks | Embedded | Crosses | Departure at an edge | Departure at a vertex | Budget(Depth) |
|---|---:|---:|---:|---:|---:|---:|
| `a_box_along_the_junction_at_rest` | 352 | 352 | 0 | 0 | 0 | 0 |
| `a_box_along_the_junction_turned` | 352 | 352 | 0 | 0 | 0 | 0 |
| `a_box_along_an_inflection_ruling` | 454 | 394 | 20 | 0 | 40 | 0 |

**Every witness certifies.**
- **At rest:** the 12 asks of the Witnesses table (`6v3/12v5`, `5v1/12v5`, `4v1/12v5`, `3v3/10v3`, `5v3/12v5`, `4v1/6v3`) read `Embedded`. So do all 352 of the test's asks.
- **Turned:** the 6 `Budget` asks read `Embedded`, as do all 352.
- **Inflection ruling:** the row's 6 asks (`11v7/12v3`, `5v1/8v5`, `5v3/12v3`) read `Embedded`. No Plane/Plane ask refuses or reads `Crosses`.
- **Design A's 44 Plane/Plane asks** (12 at rest, 12 turned, 20 on the inflection ruling) read `Embedded`, as the design fork expected once PR 9110 landed.

**What is left on the inflection ruling is not this row's.** All 60 non-`Embedded` asks are Plane/Cylinder at the cylinder `6v1`:
- 20 `Crosses` at d ≈ 5.72e-11 (`valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`);
- 40 `Departure` at a vertex, forms 2 and 3 of `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`.
