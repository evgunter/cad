---
id: main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446
kind: issue
title: Main red (slow set): bisector_nodes' rim near a node parts by operand order at the band's edges, faults at two of them, and refuses by a half-joined face's reach
status: closed
opened: 2026-12-22
priority: P1
cost: M
branch: oneround/rim-near-a-node
closed: 2026-12-24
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
  orders split different rods' rims, so the vertex each holds beside the
  node differs, by `d²/2`; its distance from the node reads
  `0.999999999696ζ` one way and `1.000000000389ζ` the other. The reading
  came with PR 9688 (the joined-end rule), whose body records those poses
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

- The re-basing gate refuses only what the move makes false
  (`Body::certify_rebased_run`), so no such arc is refused for moving.
- A carried chord's refusal in band stands by its margin
  (`chord_join::carried_chord_refusal`).
- At an edge of the band itself the two orders decide two true sizes on
  either side of it, and the row asks each cell to build at its closed form
  or refuse typed. A hundredth to either side, and everywhere else, they
  answer alike.

## Reproduce

`CAD_TOLERANCE_EPS=1e-12 cargo nextest run --cargo-profile release -p sweep --ignore-default-filter -E 'test(a_rim_near_a_node_answers_alike_in_either_operand_order)'`
