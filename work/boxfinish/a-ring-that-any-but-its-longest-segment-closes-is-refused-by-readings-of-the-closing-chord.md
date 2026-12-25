---
id: a-ring-that-any-but-its-longest-segment-closes-is-refused-by-readings-of-the-closing-chord
kind: issue
title: The boolean's surgery refuses some orders of its joins: three readings of a ring depend on which segment closes it, and only joining the shortest first hides it
status: closed
closed: 2026-12-25
opened: 2026-12-25
priority: P1
cost: H
---


Traced on main `79691bf322` at `f64`, default ε, with a throwaway hook that joins the segments in a given order. It is what stops
`a-cut-of-an-l-whose-walls-draw-equal-flips-the-order-of-the-joins-pairs`.

## The three bodies, by the order of their joins

| Body | Segments | Orders | Refuse |
|---|---|---|---|
| 1: `three_wedges_on_a_slabs_top_…`, lumps ∪ slab | 9 | 1,500 drawn | 105 `JoinDesync`, 414 `LoopTurnRead::Turn` |
| 1, slab ∪ lumps | 5 | all 120 | none |
| 2: `an_island_face_pinched_to_its_holes_ring_…`, block ∪ cube | 13 | 1,500 drawn | 259 `JoinDesync` |
| 3: `a_thin_plug_met_with_its_pipe_…`, aslant, bar ∩ pipe | 3 | all 6 | 2 `RingPathRead::InSpan` |

**Every order that builds gives one body**: the same faces with their rings, surface records, vertices, solids and count of contacts, all
passing tiers 3 and 3′. Names were not compared here.

## Why each refuses

No refusal is about a ring that exists only in the middle of the surgery. Each ring is whole when it is read. What differs is which
segment closes it, and what is still loose around it.

- **`JoinDesync`** (bodies 1 and 2): `ring_order` refuses a run whose capture is `RingHeld`, a loose half whose partner lies on another
  ring of the face. In every such refusal the capture was `RingHeld` and never `Separates`. `best_arc` accepts `RingHeld` on an outer
  loop, because the `mef` re-homes that ring by its geometry.
- **`LoopTurn`** (body 1): two short segments and a long one lie on one line, `x` in [0, ½], [½, 1] and [0, 1]. The run bounds nothing.
  `corners_on_chord` asks whether its corners lie between the closing chord's **ends**. Where the long segment closes, they do.
  Where a short one closes, a corner lies on the chord's line and past its end, so the run is taken for one that turns. It
  refused only where the long segment was joined ahead of a short one, and a short one closed.
- **`InSpan`** (body 3): `path_island_winding` aims its paths at the **closing chord's midpoint**. The ring is a triangle a few tens of ε
  across. Closed by its shortest side (24 ε) every path reads in band; closed by either other side one reads.

## Why main does not show it

Main commits the nearest pair first, so the segment that closes a ring is its longest. That is the closing chord which holds the
others' corners on a line, and the best to aim at. **These draws found no document that main refuses for its order**: 2,696 random
ones (the holed block and a cube in 2,165 poses, and 531 sets of wedges on a line against a slab), and no refusal on main
had another order, of ten drawn, that builds. Moving the third wedge of body 1 from 0.05 to 0.9 changes nothing either.
This costs users the certificate of
`mutual-germ-pairs-…`. It can cost a body too: the three-wedge document of `a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments`
refuses nearest first, however it is written, and builds in the list's order.

## The cure, as first tried

- `ring_order` takes `RingHeld` as `best_arc` does. `Separates` still refuses. Body 2 then builds in every order drawn.
- A run goes back along its chord where its corners lie on the chord's **line**. With both, bodies 1 and 2 build in all 500
  orders drawn of each, one body each. The line has to be read at the run's longest extent and not off a short chord; the trial did not do that.
- The path's aim is the midpoint of any edge of the ring, in turn, since the ring winds one way whichever closes it. Not tried.

With them no order is needed, by topology or by length.

**The split's join is not in this** (read, not run). It takes its pairs in an order of structure, face by face and along the section, and
reads which side holds the outer loop. No other caller of `ChordJoiner` was found.

**Done when** the three bodies build one body in every order of their joins, with a row that draws the orders; nothing that `Separates`
builds; and the all-mutual round of the row above is asked no order.

## Closed (2026-12-25)

- **`ring_order` takes `RingHeld`.** On a ring the winding has said the order, and a held half does not contradict it. A ring that lands
  away from its partner is refused at the join that put it there (`SolidJoin::keeps_together`).
- **A run lies on one segment** where its chord's ends hold the rest between them, or one end and a corner do
  (`join::on_one_segment`). A tie orders it only at an end that segment ends at: there the run and its chord leave one way. At the other end
  they leave opposite ways, and a tie there says nothing of them. A first form took any tie; no run was seen to use one wrongly.
- **An island's paths aim at each edge in turn**, its closing chord first, as one question (`RingPathRead::Winds`).

Bodies 1 and 2 build one body in 1,500 and 700 drawn orders, body 3 in all 6. `crates/sweep/tests/a_join_builds_one_body_in_every_order.rs` holds
the three over every rotation of the list, both ways. **Left**: `a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments`.
