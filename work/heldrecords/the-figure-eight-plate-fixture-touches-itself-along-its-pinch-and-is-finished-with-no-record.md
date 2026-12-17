---
id: the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record
kind: issue
title: The figure-eight plate fixture touches itself along its pinch line and is finished with no record, so a census at the split refuses its sides
status: closed
opened: 2026-12-07
priority: P1
cost: E
refs: [the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime, the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build]
closed: 2026-12-15
---

Found by `heldrecords/split-3prime-gate`'s measurement (the split's
finish running the whole census over each side, scratch
`heldrecords/split-3prime-gate-measure` 21401b2af, 2026-12-07).

## What

`crates/topo/tests/a_figure_eight_hole_cut_through_its_pinch.rs`
`figure_eight_plate` drills a figure-eight hole whose two lobes meet at
the origin: two vertices at `(0, 0, 1)`, two at `(0, 0, 0)` and two
edges along the pinch line `(0, 0, z)`. It finishes the plate bare
(`finished("the figure-eight plate", body, tol)`), with no record of
those touches, so the finished body says it touches nothing. Today's
gate confirms records and searches for none, so the fixture passes.

## Measured

Split by `x + y = 0` (the pinch line in the plane), the side above
refuses at a split whose finish runs the census, at every ε
(default, 1e-6, 1e-12), in
`a_figure_eight_hole_cut_through_its_pinch_keeps_each_lobe_on_its_side`:

    UnrecordedContact { VertexVertex } at (0, 0, 1) and at (0, 0, 0)
    UnrecordedContact { EdgeEdgeOverlap } at (0, 0, 0.5)

The census is right: these are the operand's own touches, carried
unchanged onto the side.

## Direction

The fixture holds its touches: either the plate is built through a door
that records them, or the hand-built fixture is finished with the
records of its pinch (`Built::recording`). It is one of the class the
gate row counts as "hand-built fixtures that touch themselves, finished
bare" (`the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`).

## 2026-12-07 — the fixture holds its records; the census on the split's above side waits on a design row (`heldrecords/split-records`)

`figure_eight_plate` is finished holding the three records of its pinch
(`Built::recording`, the two vertex pairs and the edge pair along
`(0, 0, z)`). The split's side `x + y ≤ 0` keeps the plate's cells and
all three records and passes the census on them at every ε. The side
`x + y ≥ 0` holds the split's copies: its two vertex records carry, but
the edge–edge record has no image on the two copied edges, because the
split's lineage states no fate for an in-plane edge it copies onto the
other side. That fate is the open `design: true` row
`work/cleavetail/the-split-keeps-an-in-plane-edge-it-doubles-at-a-dead-key.md`
(evidence added there). Pinned red at every ε:
`the_census_passes_on_each_split_sides_records`. The row stays open on it.

## Closed (2026-12-15, `heldrecords/edge-copies`, PR 9340)

The CLEAVETAIL row it waited on is closed by the same PR: the split's
lineage holds each pinch edge by itself and the chord the join minted
along it on the other side, so the plate's edge–edge record lands on
the two copies there. `the_census_passes_on_each_split_sides_records`
is an ordinary green test: both sides pass the census on their records,
three each (the above side's count went from 2 to 3).
