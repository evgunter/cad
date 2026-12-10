---
id: a-rim-fifteen-zeros-off-a-node-ties-two-rims-at-higher-order-and-the-union-ends-result-invalid
kind: issue
title: A cap fifteen zeros off a node ties a rim arc and a line at a lune's corner, and the union ends ResultInvalid as a kernel fault (bisector_nodes slow row red on main)
status: closed
pr: 8269
branch: embedcorner/gate-standing
opened: 2026-12-04
priority: P1
cost: M
closed: 2026-12-09
---


Found by `embedcorner/arc-overlap-tie`'s sweep (an instrumented
`tied_vertex::settle` over sweep's slow rows, harness on
`embedcorner/arc-overlap-tie-measure`).

**Witness:** the slow row
`crates/sweep/tests/bisector_nodes.rs`
`a_rim_near_a_node_answers_alike_in_either_operand_order` (`:741`) is
red on main `4ef0e25e4` (dev build, default ε):

```
one cap, 15.000000000000002 zeros off, A ∪ B: a kernel fault: Err(ResultInvalid { findings: NotFinished { findings: [
  TiedVertexUnread { vertex: VertexKey(9v1), edges: [EdgeKey(22v3), EdgeKey(17v1)], cause: HigherOrder },
  TiedVertexUnread { vertex: VertexKey(11v1), edges: [EdgeKey(23v3), EdgeKey(18v1)], cause: HigherOrder },
  TiedVertexUnread { vertex: VertexKey(15v1), edges: [EdgeKey(22v3), … }, … ] } })
```

The same message on the arc-overlap-tie branch. The branch logs every
curved `HigherOrder` tie that reaches `settle` there (12 of them in this
test), and every one is still refused. The census's curved pass does
not read the two rims as one circle: the cap stands 15 band-zeros off
the node, past the one-curve reading's band. So the branch leaves this
row as main has it.

**What refuses:** tier 3's tied vertex (`tied_vertex::settle`). `B`'s
rim crosses `A`'s wall twice, `2d` apart, and between the crossings
bulges out of it by `d²/2`, so a union keeps a lune of `B`'s cap: a
face between the rim arc and the straight line where the cap's plane
cuts `A`'s wall. At each crossing the lune's two edges, **a circle and
a line** (not two circles, as this row first said), leave along one
ray. Their relative curvature is 1, so they part at second order; the
parting reads Zero at both bounds of the arm only because the arm,
`2d`, is short (`HigherOrder`, whose sentence "the two curve alike"
is false here). At 30000 zeros the same width reads in band
(`InBand`). The two refusals below are one width read either side of
ε (`design/rim-near-a-node.md` on
`embedcorner/design-rim-near-a-node-a` and `-b`). The boolean returns the
finished body's refusal as `ResultInvalid`, which the row counts as a
kernel fault. Its doc asks that every pose build at the closed forms or
refuse with one kind of refusal.

**Not measured:** when the row went red (8097, the tied vertex, is the
likely cause; not bisected), and whether its other poses and ε rows
hold. `work/tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order.md`
and `work/tang/two-caps-one-off-the-station-desync-the-join.md` name
this test for other poses.

**The question:** whether a union whose tie is not jet-determinate
should refuse typed at the boolean's door (a `TiedVertexUnread` the
caller can act on) rather than as `ResultInvalid`, or whether the pose
should part one order down; and in either case, re-pinning the row.

## Past the higher-order ties, an in-band one (2026-12-04, PR 8189's review, NOTE-2)

The FULL review of PR 8189 ran this row with every curved `HigherOrder`
tie passed (a probe toggle in `settle`, `PRE8097`, on
`embedcorner/review-arc-overlap-tie`). The pose at 15 zeros then clears.
The row next fails at "one cap, 30000 zeros off" with
`TiedVertexUnread { cause: InBand(tied_vertex_parting) }` (margin
1.8e-9). So clearing `HigherOrder` alone does not make the row pass. The
question above has two refusals to answer: a tie that parts past second
order, at 15 zeros, and one whose parting is in band at its arm, at
30000.

## A second row red on the same tie (2026-12-05, from TESSLANE, PR 7615's hosted run)

`bisector_nodes::an_edge_near_a_node_crosses_through_the_bisector_planes`
is red on main beside this row's: at `δ = 3e-7`, `(A, B)` ∪, it ends
`TiedVertexUnread` with cause `HigherOrder`. Seen on main `98189aee34`
in nightly run 47483587819 and, with the same message, on PR 7615's
hosted run (a mesh unit that reaches no Boolean code). No open row named
it before this section; whether it is this row's tie or a neighbour of
it is this row's owner's to say.


**Closed (2026-12-09) by PR 8269** (`embedcorner/gate-standing`, merged `ce6be96014`). The rim row `a_rim_near_a_node_answers_alike_in_either_operand_order` now pins each offset exactly. Every refusing cell asserts its class: `Limit` (row 2) where the lune's width reads Zero, and `Margin` (row 1) where it reads in band. The intersections and the other difference build at their closed forms. `an_edge_near_a_node_crosses_through_the_bisector_planes` passes: its cells stand `Limit` on `Narrow(Zero)`. `the_near_node_poses_at_the_witness_band`, still red on main, is held by `work/green/main-red-the-near-node-poses-at-the-witness-band-again.md`.
