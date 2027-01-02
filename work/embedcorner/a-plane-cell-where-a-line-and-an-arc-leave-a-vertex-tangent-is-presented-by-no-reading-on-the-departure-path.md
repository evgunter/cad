---
id: a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path
kind: issue
title: A plane face's cell where a line and an arc leave a vertex tangent is presented by no reading on the departure path (a horn across its shared line or at its tip alone, or a straight corner at a vertex shared alone), so the pair splits Departure to the depth floor
status: closed
opened: 2026-12-10
priority: P1
cost: M
refs: [a-horn-on-a-curved-faces-chart-is-read-by-no-corner, a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth, an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator, the-fillet-junction-boxes-refuse-departure-at-the-shared-edge-once-parted-beside-it, the-inflection-ruling-box-refuses-budget-on-26-asks-untraced]
branch: embedcorner/line-arc-tangent
closed: 2026-12-28
pr: 11495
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

## Re-measured on main (2026-12-14, EMBEDCORNER lane corner-unshared)

Both units this row waited on have landed: the horn at one tied end (PR 9069) and the corner read whatever the pair shares (PR 9076). So the row is open again, not parked.

Measured locally on main `0d6a635923` (PR 9076's merge; it holds EMBED's PR 9110 and EMBEDCORNER's PRs 9069 and 9076), with EMBEDWALK's gate-log instrument (`c35a079c5`, `e8fce50e3`, `d134adc17`) cherry-picked on. The run is MEASUREMENT ONLY, on the unpushed probe branch `embedcorner/remeasure-probe`, at the default ε. Asks are compared position by position with EMBED's `embed/corner-order-up` (`42d8d1c18d`) under the same instrument, as PR 9076 measured it.

| test | asks | Embedded | Crosses | Departure at an edge | Departure at a vertex | Budget(Depth) |
|---|---:|---:|---:|---:|---:|---:|
| `a_box_along_the_junction_at_rest` | 352 | 352 | 0 | 0 | 0 | 0 |
| `a_box_along_the_junction_turned` | 352 | 352 | 0 | 0 | 0 | 0 |
| `a_box_along_an_inflection_ruling` | 454 | 394 | 20 | 0 | 40 | 0 |

**Form 1 certifies.** The at-rest horns across a shared line (`1v1/5v1`, `1v3/8v3`, `2v1/4v1`, `1v1/2v3`, 10 asks) read `Embedded`, as does every ask of both box tests.

**Form 2 without `v` certifies.** On the inflection ruling, `2v1/9v5` reads `Embedded`. On the base, the asks that refused at `2v1/16v1` now refuse first at `6v1/15v1`, at a vertex.

**Forms 2 and 3 at a vertex alone do not.** On the inflection ruling, every non-`Embedded` ask is Plane/Cylinder at the cylinder `6v1`:

| pair | asks | verdict |
|---|---:|---|
| `1v1/5v3` | 12 | `Departure` at a vertex |
| `2v3/8v1` | 8 | `Departure` at a vertex |
| `6v1` against each of `11v3`, `12v3`, `13v3`, `14v1`, `15v1` | 4 each, 20 | `Departure` at a vertex |
| `6v1` against `9v3`, `10v5`, `12v3`, `14v5`, `11v3`, and `4v3/6v1` | 20 | `Crosses` at d = 5.7249e-11 to 5.7250e-11 |

Against the base the inflection ruling moved:
- 40 `Departure` at an edge (all Plane/Plane) → 0;
- 24 `Departure` at a vertex → 40;
- 20 `Crosses` (d ≈ 2.28e-10 on the base) → 20 at d ≈ 5.72e-11, on the same `6v1` pairs.

**No new shape.** These are forms 2 and 3. PR 9076's probe showed that at a vertex alone their plane cells are presented: the horns are refused by the line reading as along the line's own ray, which 9069's tie reading now takes where a tie is kept. The pair is still not parted. This run does not trace which reading presents each cell on main.

## What it waits on (2026-12-14, EMBEDCORNER orchestrator)

The question the design fork routed to Ev is decided (`[ev]` PR 9070): an edge leaving a vertex tangent into another face's corner is the body's tangency. Tier 3 keeps it as a fact holding the side only, built in `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`. The design sequences it after PR 8408's three distances (EMBED's `the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`). Those three distances are also what the crosses trace named as the cause of the 20 `Crosses`. So this row is parked on PR 8408's row. When it lands, re-measure the inflection ruling first, then build the tie's producer against what is left.

## Re-parked (2026-12-20, EMBED orchestrator)

PR 8408 landed two of the three distances (a part off what is shared; neither face wholly within the other's band). The second, the rest of an edge that meets what they share, is EMBED's `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`; its design question is `[ev]` PR 9619. The design sequences this row after all three, so it is re-parked on that unit.

The inflection ruling was already re-measured, by that unit's lane with `embedwalk/budget-remeasure-instrument`, f64, on main `b7d49949f8` and near-run `0989f6cd3b` alike:
- 434 `Embedded`, and 20 `Uncertified Departure` at the vertex: `6v1` against `4v3`, `9v3`, `10v5`, `12v3` and `14v5`, 4 each;
- no `Crosses` at ε 1e-9 or 1e-12;
- each of those asks costs about 74 s at 1e-9 and 5 s at 1e-12.

## Open again (2026-12-24, EMBED orchestrator)

The rest of an edge that meets what two faces share is asked now (PR 10220), so
all three of the distances this row was sequenced after are on main. What is
left is the 20 `Uncertified Departure` above, `6v1` against five faces it meets
at a vertex alone. The rests are asked after a pair is parted, so they do not
answer these; the counts have not been read again since 2026-12-20.

## Dispatched (2026-12-26, EMBEDCORNER orchestrator)

The design flag is off: the question this row held was split by the 2026-12-12 fork, and what it left for
forms 2 and 3 was decided by Ev on `[ev]` PR 9070 (the edge leaving a vertex tangent into another face's corner
is the body's tangency, kept by tier 3 as a fact holding the side only). Everything that decision was sequenced
after is on main. Lane `embedcorner/line-arc-tangent` re-measures the three box tests on today's main first,
then builds the fact's producer
(`a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`, second bullet) against what is left.

## Measured and built (2026-12-26, lane `line-arc-tangent`)

**On main** (`2c82a2e543b`, EMBEDWALK's instrument, hosted runs 51923193800 at ε 1e-9 and 51923195664 at the least ε, f64): the inflection ruling reads 414 `Embedded`, 20 `TangentContact` at shared edges (filed in `work/embed/`), and 20 `Uncertified Departure` at a vertex: `6v1` against `4v3` and `9v3` at `24v1`, and against `10v5`, `12v3` and `14v5` at `25v1`, 4 asks each. Each spends the walk's 40 levels, about 13 s at 1e-9.

**Their shape** (a trace on the same branch logs each vertex and every half-edge leaving it): form 3. `6v1` is the concave fillet cylinder. Its corner at the vertex is straight, between two ruling edges along `±z`. The box's plane face meets it at the vertex alone. One of that face's edges runs along the wall `y = 1` and leaves the vertex tangent into `6v1`'s corner, bending into `6v1`'s material.

**With the lane's change** (tier 3 keeps that edge, the face and the side it bends to; the departure reads the fact at a vertex shared alone): runs 51926498920 (ε 1e-9) and 51926500836 (least ε), on `embedcorner/line-arc-tangent-measure2` and `…-measure2-least`. The inflection ruling reads 434 `Embedded` and the same 20 `TangentContact`. All 20 `Departure` asks now read `Embedded`. `at_rest` and `turned` are unchanged at 346 and 6. The inflection test takes 27 s, where it took 335 s.

## Closed (2026-12-28)

PR 11495 merged as `2ff978d5abe`. On main at 2c82a2e the three fillet junction box tests read no `Crosses`, so the
fillet row's close condition already held. The PR adds tier 3's `IntoCorner` fact (Ev's ruling on PR 9070) and the
departure's `into_corner` reader: the inflection ruling's 20 `Departure` asks read `Embedded` (27 s, from 335 s).
A side whose edge has a face on the corner face's own carrier keeps no fact (fitted NURBS edges read a false bend
there). Left open: the Zero-bend reading is Ev's question
(`a-zero-bend-into-a-corner-that-leaves-the-face-at-third-order-keeps-no-fact`); `bend_off` takes a fitted edge's
second derivative as exact, written in the PR body; the pinned 12 pairs against the census door's 20 asks are not
reconciled.
