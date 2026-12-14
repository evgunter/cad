---
id: a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path
kind: issue
title: A plane face's cell where a line and an arc leave a vertex tangent is presented by no reading on the departure path (a horn across its shared line or at its tip alone, or a straight corner at a vertex shared alone), so the pair splits Departure to the depth floor
status: open
opened: 2026-12-10
priority: P1
cost: M
design: true
refs: [a-horn-on-a-curved-faces-chart-is-read-by-no-corner, a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth, an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator, the-fillet-junction-boxes-refuse-departure-at-the-shared-edge-once-parted-beside-it, the-inflection-ruling-box-refuses-budget-on-26-asks-untraced]
---

## Finding

Traced by EMBEDWALK's lane `embedwalk/junction-trace` (2026-12-10) on
`embedwalk/junction-trace-probe`, MEASUREMENT ONLY. This is main
`2ec87308a4` with the gate's ask logged and passed. For every ask that
refuses, it logs:
- the near-path pairs at the floor;
- the exit `injective::first_order` took;
- both presentations;
- tier 3's ties at the near vertices.

Hosted probe runs 48578821480 and 48581642102 (`sweep`, default ε).

**The shape.** A plane face's cell holds a vertex `v` where a line and
an arc of its boundary leave tangent, or holds both of them near `v`.
`present` (`present_plane` → `curved_walls`) reads it
`Unpresented::Local(None)`. Each smaller cell holding `v` reads the
same. `first_order` takes the `unpresented-split` exit
(`Split { Departure }` with a side `Err`) at every depth, and at depth
40 the walk refuses `Uncertified { arm: Departure }`. Three forms are
measured:

1. **A horn whose line is shared.** The face lies between the line and
   the arc, which leave `v` along one ray. Tier 3 keeps a tie at `v`
   between the two (e.g. `12v1: [24v1, 11v1]`). The partner holds the
   line at about 90°. The partner's piece along the line is signed by
   the horn's carrier, and the partner's carrier would sign a piece
   whose zero is that line. There is no piece to sign.
2. **A horn's tip at a vertex shared alone**, against a cylinder
   tangent there to the horn's line (an inflection ruling's concave
   wall). The tie is kept, but `tied_apart` reads presented pieces,
   and the plane has none. A cell holding the arc and the line near
   the tip without `v` reads `Local` the same way.
3. **A straight corner** (the line running on into the arc, the face
   on one side of both) **at a vertex shared alone**, against such a
   cylinder. No tie is kept. With the line shared, the same corner is
   presented through the corner
   (`an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator`).
   With `v` alone it is not.

PR 8142 dropped a plane horn reader, having measured that "on a plane
the same cells are read by the first-order readings once the strut
below the horn is read at second order"
(`a-horn-on-a-curved-faces-chart-is-read-by-no-corner`). These bodies
are not read that way.

## Witnesses

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`:
10 of its 36 refusing asks are form 1, each refusing at the shared
line. The horn is the sliver face between the box's side `y = 1` and
`A`'s fillet arc, past `(0.8, 1)`:

| horn / partner | asks |
|---|---:|
| `1v1` / `5v1` | 2 |
| `1v3` / `8v3` | 2 |
| `2v1` / `4v1` | 4 |
| `1v1` / `2v3` | 2 |

Ask 55 is an example. `1v1` is `z = 0.5`. Its cell
`u ∈ [−0.2, −0.19932]`, `v ∈ [0.24902, 0.25]` holds `11v1` (the line
`y = 1`, `x ∈ [0.8, 1.5]`), `24v1` (the arc) and `12v1` at
`(0.8, 1, 0.5)`, tied `[24v1, 11v1]`. `5v1` is `y = 1`. It is
presented as a two-line `Pair` along `11v1`.

`sweep` `…::a_box_along_an_inflection_ruling` has 44 asks in these forms,
all of them `Departure`:
- **form 2**: 32 asks at a vertex alone (`6v1`/`14v1`, `6v1`/`11v3`,
  `6v1`/`13v3`, `6v1`/`12v3`, `2v3`/`8v1`, `1v1`/`5v3` and others,
  both poses);
- **form 2 without `v`**: 4 asks at a shared line (`2v1`/`9v5`,
  `2v1`/`16v1`, turned);
- **form 3**: 8 asks at a vertex alone (`4v3`/`6v1`, `6v1`/`9v3`, both
  poses).

## What a fix needs

This is a design question. A horn's part lies on the line's face side.
The line's half-plane, cut to the cell, is a superset of it wherever
the arc stays on that side over the cell. A circle tangent to the line
does. Tier 3's tie gives the side. That reading would hand the carrier
arm (form 1) and `tied_apart` (form 2) a piece to sign. Whether to
read it so, or by a horn presentation of its own, is not settled
here. Form 3 needs the corner reading at a vertex shared alone. Once
presented, forms 2 and 3 part only at second order (the cylinder
bends off the line as `(x − 0.8)² / 0.4`). That is not measured.


## The design fork's outcome (2026-12-12, EMBEDCORNER orchestrator)

Three designers weighed this row together with its two siblings (`analysis/design-fork/a-line-arc-junction-on-a-plane`) and agreed on the following.

**Row 3** (`an-arc-leaving-…-parted-by-no-separator`): its premise is wrong. Read from its shared line, face A is signed at first order by the partner's plane. Measured by one designer: EMBED's `embed/corner-order-up` (`9485774b7`) plus main turns all 44 of its asks `Embedded`. On today's main those asks read `Crosses`: P0 `valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`. It closes when EMBED's unit lands.

**Row 2** (`…-presented-by-no-reading-on-the-departure-path`):
- horns at a shared line → unit `a-plane-horn-at-one-tied-end-is-read-from-its-line`;
- a vertex shared alone → unit `a-plane-corner-is-read-whatever-the-pair-shares`.

Forms 2 and 3 meet a question for Ev once presented: an edge leaving a vertex tangent into another face's corner, and whether tier 3 keeps that as a fact. It goes to Ev after `embedcorner/crosses-trace` traces the 20 Plane/Cylinder `Crosses` at d ≈ 2.28e-10.

**Row 1** (`…-read-whole-on-the-distance-path`): stale on main. Neither box witness refuses on a budget now. `join2_r1_probes` is re-measured in `a-plane-corner-is-read-whatever-the-pair-shares`'s lane.

## Its units landed (2026-12-14, EMBEDCORNER orchestrator)

Both units the design fork split this row into are on main: the horn
at one tied end (PR 9069) and the corner read whatever is shared (PR
9076). What is left is to re-measure this row's witnesses on main and
close it, or file what remains. The edge leaving a vertex tangent into
another face's corner is decided (Ev, PR 9070) and tracked in
`a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`.
