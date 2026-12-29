---
id: the-fillet-junction-boxes-refuse-departure-at-the-shared-edge-once-parted-beside-it
kind: issue
title: The box along a fillet's line-arc junction, its pair beside the shared edge parted, refuses Uncertified Departure at the edge on every ask that refused Budget
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

Measured by the probe pair of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10): the gate's ask logged and passed
(`embedwalk/budget-remeasure-instrument`'s hook) on main `1d2cc6898b`
(probe run 48551287210) and with that row's fix (run 48551296845).

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`
asks 352 solids. On main 316 are `Embedded`, 10 refuse `Budget(Depth)`
(`3v3`/`10v3`, `4v1`/`6v3`, `5v1`/`12v5`, `5v3`/`12v5`, `6v3`/`12v5`, two
asks each) and 26 refuse `Uncertified { arm: Departure }` at an edge.
With the fix the same 316 are `Embedded` and none refuses on a budget:
the 10 refuse `Uncertified { arm: Departure }` at an edge, naming the
same face pairs, in 0.12 s to 0.56 s where they took 0.38 s to 1.04 s.
So past the distance path those asks meet a pair on the shared edge
that the departure arm does not certify. The 26 that refused it on main
still do. None of these is traced: which edge, which cells, and
whether it is the tangent end of the shared edge (the line `26v1`
ending where the arc `30v3` leaves it) or the box face tangent to the
arc's wall along the ruling, which
`work/embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth.md`
may cover.

## Traced (2026-12-10)

Lane `embedwalk/junction-trace`. The harness is
`embedwalk/junction-trace-probe`, MEASUREMENT ONLY: main `2ec87308a4`
with `embedwalk/budget-remeasure-instrument`'s hook. For each ask that
refuses, it logs the near-path pairs at the floor, with:
- the exit `injective::first_order` took;
- both presentations;
- what each carrier arm read of each piece;
- tier 3's class of the shared edge and its ties at the near vertices.

Hosted probe runs 48578821480 and 48581642102 (`sweep`, default ε).
Both runs give the counts above: 316 `Embedded`, 36
`Uncertified { arm: Departure }` at an edge.

Every one of the 36 is a pair at a vertex where the line meets the
fillet's arc, or at the end of the fillet wall's tangent ruling. Each
pair is still splitting `Split { Departure }` at depth 40, and the walk
refuses it there. No other exit fires (`walled`, `held-unread`,
`stuck-no-lens`). The 10 this row named and the 26 that refused on
main part three ways:

| cause | asks | exit | routed to |
|---|---:|---|---|
| A straight line→arc corner against the wall plane holding the line: both presented, nothing parts them (the 10, and `4v1`/`12v5`) | 12 | final split | `work/embedcorner/an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator.md` (new, P1) |
| A plane horn (the sliver face between `y = 1` and the arc) across its shared line: the horn's cell unpresented (`Local`) | 10 | unpresented split | `work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path.md` (new, P1) |
| Plane/Cylinder across the fillet wall's ruling, classed `Seam`, at its end vertex | 14 | final split | `work/embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth.md` (evidence added) |

So the question here was not the walk's, and not one small arm. The
first cause needs a second-order reading at the vertex, and the second
needs a presentation that PR 8142 dropped. Both are design questions on
EMBEDCORNER's ground. The row is parked on the three rows above. Once
they land, the test's 36 asks are re-measured here.

Not verified:
- any eps row but the default;
- `a_box_along_the_junction_turned` past its `Budget` refusals
  (`work/embedcorner/a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path.md`);
- whether cells of the `Seam` ruling away from its end certify.

## Measured on main (2026-12-14, EMBEDCORNER lane corner-unshared)

The fired trigger `an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator` is pruned: that row closed on this measurement.

On main `0d6a635923`, with EMBEDWALK's gate-log instrument cherry-picked on (MEASUREMENT ONLY, local, default ε), `a_box_along_the_junction_at_rest` and `a_box_along_the_junction_turned` read **352/352 `Embedded`** each: no `Departure` and no `Budget`.

The remaining blocker is the inflection ruling's forms 2 and 3, all Plane/Cylinder at `6v1`. It is this row's to say whether that blocker still bears on it, or whether it closes on the two box tests.

## Trigger fired (2026-12-28, EMBEDCORNER orchestrator)

`a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`
closed with PR 11495 (`2ff978d5abe`): tier 3 keeps an `IntoCorner` fact and the departure reads it. On that
branch the inflection ruling's 20 `Departure` asks read `Embedded`. The junction boxes' own refusals were not
re-measured against this row's asks, so it is opened for EMBEDWALK to re-measure; the PR files
`work/embed/the-fillet-junction-boxes-refuse-tangent-contact-not-one-sign-at-shared-edges-on-main.md` (P2) for
what the boxes still refuse.
