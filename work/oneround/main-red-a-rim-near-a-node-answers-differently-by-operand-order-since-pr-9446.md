---
id: main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446
kind: issue
title: Main red (slow set): bisector_nodes' rim near a node parts by operand order at the band's edges, faults at two of them, and refuses by a half-joined face's reach
status: closed
opened: 2026-12-22
priority: P1
cost: M
branch: oneround/rim-near-a-node
closed: 2026-12-26
pr: 11608
---


## Finding

Found by ONEROUND main-reds (`oneround/main-reds`), sweeping nightly run 50980679397 (main `3787c9bca9`, 2026-12-22). Nightlies compared: d15 `659e1a5898` (before every ONEROUND merge), d16 `065417abc3`, d19 `819bd42a26`, d20 `3cee88e99a`; d17 and d18 built no suite.

`sweep::all` `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`
(`crates/sweep/tests/bisector_nodes.rs`, slow set) is red at 1e-12
(shard 5) at d22, panicking near line 734. At d19–d21 it was red at the
default ε (shard 1), at 1e-6 and at 1e-12, near line 739. It was green at
d15 and d16.

## The cause

**Not PR 9446**, which this row named and its id keeps: probed with every
cell printed, that merge's first parent (`4e37c7343`) and the merge
(`09d0cba289`) answer alike in every cell at 1e-6, 1e-9 and 1e-12. On
main at `fae821ac7` the row was red for four reasons:

- **`B`'s cap one zero past the station, and both caps one zero off.** The two
  orders split different rods' rims, and each reads the distance off the
  vertex it holds beside the node: `0.999999999696ζ` one way and
  `1.000000000389ζ` the other. The two part by `6.9e-10` of themselves,
  the rounding of coordinates near 1 (the true distances, `d` and
  `d(1 + d²/8)`, part by `1.3e-13`). The reading came with PR 9688 (the joined-end rule), whose body records those poses
  moving.
- **The same poses' second reading, at the join**, of the arc's end
  against that vertex, read in band and stood as a kernel fault, as did
  the width of a one-cap pose's arc ten zeros off
  (`a-cap-ten-zeros-off-a-node-aborts-at-the-join`).
- **At `0.03·√escalate`, at 1e-6** (this row said 0.3): where the finish
  moves an end of the short arc beside the node, the re-basing gate read
  the arc's wedge again, at the reach of its two faces as they stood half
  joined: `9.33ζ`, where the mint and the gate at rest read `16.77ζ`. Which
  copy's end moves follows the order.
- **The row's pins at 0.3 and 1·√escalate were stale**: all six cells
  build there at every ε.

## What closed it

- The re-basing gate refuses a move whose ends are not shown to lie on the
  edge's curve, and carries a failure that reads no end
  (`Body::certify_rebased_run`), so no such arc is refused for moving.
- A carried chord on a closed form refuses by its margin where its end is
  in band of its vertex (`chord_join::section_pin_refusal`), and where its
  faces' angle or the width across it is (`section_arc_refusal`).
- At an edge of the band itself the two orders' readings round to either
  side of it, and the row asks each cell to build at its closed form or
  refuse typed. A reading that both orders share would cure it
  (`work/embedcorner/the-lune-at-the-band-edge-answers-by-operand-order.md`).
  A hundredth to either side, and at every other offset, each pose answers
  as the row's `Owes` says: alike, or each by a margin where it is in band
  of more than one decision, or by what the cell keeps of a lune.

## Reproduce

`CAD_TOLERANCE_EPS=1e-12 cargo nextest run --cargo-profile release -p sweep --ignore-default-filter -E 'test(a_rim_near_a_node_answers_alike_in_either_operand_order)'`
