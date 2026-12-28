---
id: a-run-on-one-line-with-no-tie-at-its-ends-refuses-under-some-orders-of-a-joins-segments
kind: issue
title: A ring's run that goes back along one line past an end of its chord, with no tie at the other, refuses, and whether a join meets one follows its order
status: open
opened: 2026-12-25
priority: P1
cost: M
blocked_on: []
---

**Found** driving 1,803 chains of five or six wedges, united in turn and then taken with a slab, on main at 838908d89d and with PR 11156 and PR 11167. Two unions that main builds refuse there, both `LoopTurnRead::Turn` in band with a margin of 0.0, on
two edges `Together`. The slab is `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5], and a wedge the triangle from the line `y = 2, z = 1` to the points at two angles and distances, over a range of `x`. The last column is the corner that its
profile starts at.

**Chain 1609**, the lump united with the slab, 12 segments. 41 of 150 drawn orders of that union refuse so, and 109 build main's body:

| a | b | q₁ | q₂ | x | from |
| --- | --- | --- | --- | --- | --- |
| 180° | 225° | 0.6086 | 0.6581 | 0.875 to 2.125 | 2 |
| 225° | 270° | 0.8429 | 0.5039 | 1.875 to 2 | 2 |
| 0° | 90° | 0.6957 | 0.6667 | 0.875 to 2.125 | 0 |
| 90° | 135° | 0.3205 | 0.3174 | 1.25 to 2.375 | 1 |
| 90° | 180° | 0.2636 | 0.2801 | 1.875 to 2.25 | 2 |

**Chain 623**, the same:

| a | b | q₁ | q₂ | x | from |
| --- | --- | --- | --- | --- | --- |
| 90° | 180° | 0.6928 | 0.6954 | 1 to 2.25 | 1 |
| 270° | 0° | 0.3244 | 0.6109 | 0.75 to 1.125 | 1 |
| 0° | 90° | 0.7801 | 0.5404 | 1.25 to 1.75 | 1 |
| 135° | 225° | 0.2893 | 0.6999 | 2 to 2.875 | 1 |
| 315° | 0° | 0.3596 | 0.5627 | 1.625 to 2.25 | 2 |

**What refuses** (`flat_run_turn`, traced on both). A ring of the slab's top is closed while its run lies on the line `y = 2`:

| | the run | the chord that closes it | ties at its ends |
|---|---|---|---|
| 1609 | `x` = 1.25, 0.875, 1.875 | 1.875 to 1.25 | none |
| 623 | `x` = 2, 2.25, 1.75 | 1.75 to 2 | none |

In each the run goes past the chord's start and comes back over it, so it lies on one segment, from the far corner to the chord's end, and encloses nothing. `on_one_segment` asks that segment only where a tie stands at the end it ends at. Here none does, so the
run has no record to order it, and the refusal is its turn's.

**Why main does not meet it here.** Whether a ring closes with such a run follows the order of the segments. The join's nearest-first order closes a ring by its longest segment, so no corner of a run on the line lies past its chord. The list's order can close one by a shorter one.
(Main's run was not traced on these two.)

**What could order it, not tried.** The run is a sliver of no area. Either order then names the same solid, if the pieces still loose stay with their partners, and that is what a slit's order is read by (`best_arc`, `capture_rank`).

**It refuses in part of the orders, and never builds another body.** Five more documents of the review's do so (`wlong` 461, 818, 1449, 1682, 1979 on `review/join-order`): of 40 drawn orders of each operation, 24 to 36 build main's body, and the rest refuse.

**Done when** both unions build main's body in every order drawn, or the refusal is shown to stand for something the solid needs.

**Five more documents** (2026-12-25): `wlong` 461, 818, 1449, 1682 and 1979 of
the review's generator (`review/join-order` at 405ff28b82), eight operations
that today's main (fd87bd8bc9) builds and that refuse so with PR 11156,
PR 11167 and the unit after them. Over 52,957 operations of that generator
these and `wlong/1400`
(`a-fate-cuts-end-lies-in-no-corner-under-some-orders-of-a-joins-segments`)
are all that the three cost, against 122 that they gain.

**And eight more**, of seeds drawn after (the same generator at f4306f3148,
main at 8cbdcbd95a against PR 11263's head): `wlong` 10023, 10048, 10277,
11101, 11388, 11429, 11841 and 11967, ten operations.

## The runs come from collinear edges that overlap (2026-12-27)

33 operations of 15 lumps refuse so in the join's own order on main at ab2bb5d9a03: the two chains above and 13
of the `wlong` seeds. In other orders 20 of them build one body, and 13 meet other refusals.

1. **All 15 lumps have edges of their own that overlap along one line** in the slab's top, with no vertex where
   the one ends inside the other. That is where a run gets to go past its chord's end and come back.
2. **Parted at each other's ends by hand, before the operation, 0 of the 33 build.** Each then refuses on
   `Coincidence(Sectors, Moot)`, `GermOrderRead::Order` at a margin of 0.0, in every order drawn: two vertices of
   the lump stand at one point, each with an edge that runs the same way along the line, and nothing orders the
   two tied germs (`star/order.rs`). The run's own refusal is gone.
3. **The same parting builds** 5 of 5 documents that refuse `LineWedges`, and 5 of 10 that refuse on a fate cut's
   end, by volume. The other 5 become `ResultInvalid`. Of 40 operations that build on main it loses none.
4. **So the cure is in the join and not in the turn**: overlapping edges of one operand are parted there, where
   the records follow and the two runs' sides order the tied germs. That is what
   `a-slab-less-two-wedges-that-touch-along-a-line-in-its-top-refuses-line-wedges` builds.

**First step**: the 33 on that row's commit. The harness and the documents are on
`boxfinish/probe-parted-collinear` at e1f8da17b1e: `crates/sweep/examples/review_join_order.rs` (`rows 0 0 30`, and
`wlong <seed> <seed + 1> 12`), the seeds in `probe/parted/run33.sh`, and `probe/parted/pv.py` for the volumes.

## What it needs (2026-12-27)

**The parting in the join is there, and it does not reach these**: with the harness above, 13 `wlong`
seeds and 12 orders of each, one operation of `slab ∖ lump` more builds than on main (seed 623, by
volume), nine still refuse on `LoopTurn` and one on another open reading.

**Parting the lines cures it, and nothing asks for the parting yet.** All these lumps hold edges of
their own that run along each other in the slab's top and share no vertex. With those parted at each
other's ends before the join (`boolean/reduce.rs`, `part_in_face`), no `LoopTurn` refusal is left in 15
`wlong` seeds (461, 818, 1449, 1682, 1979, 10023, 10048, 10277, 11101, 11388, 11429, 11841, 11967, 1609
and 623), where there were 725 over 30 drawn orders of each operation, and no operation's answer
hangs on its order.

An operation is done again with its lines parted only where its gate has *decided* that the sheets on a
line pair against the material (`boolean/ops.rs`, `boolean_door`). Here the refusal is an escalation:
the run's turn reads in band, at an exact zero. Over a box an escalation says to split, so it may start
nothing. What is needed is the finding stated as decided: that the run goes back along one line, which
its edges lying on one line say with no turn measured. That finding could then ask for the parting as
the gate's does.
