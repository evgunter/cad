---
id: main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446
kind: issue
title: Main red (slow set): bisector_nodes' rim near a node answers differently in the two operand orders since PR 9446
status: dispatched
opened: 2026-12-22
priority: P1
cost: M
branch: oneround/rim-near-a-node
---


## Finding

Found by ONEROUND main-reds (`oneround/main-reds`), sweeping nightly run 50980679397 (main `3787c9bca9`, 2026-12-22). Nightlies compared: d15 `659e1a5898` (before every ONEROUND merge), d16 `065417abc3`, d19 `819bd42a26`, d20 `3cee88e99a`; d17 and d18 built no suite.

`sweep::all` `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`
(`crates/sweep/tests/bisector_nodes.rs`, slow set) is red at 1e-12
(shard 5) at d22, panicking near line 734. At d19–d21 it was red at the
default ε (shard 1), at 1e-6 and at 1e-12, near line 739. It was green at
d15 and d16.

## The merge

**PR 9446**, high confidence: hosted probe run 51172715498 on its head
is red at line 739, as at d19, and the PR 9015 head, which contains 9446's
main base, is green (run 51164954800). The topical items in
`work/embedcorner/` and `work/tang/` that name the row were opened
before d16 and are about other rims.

## Reproduce

`CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p sweep --ignore-default-filter -E 'test(a_rim_near_a_node_answers_alike_in_either_operand_order)'`

## Not a wrong answer

The row has 528 cells. Run with its assertions removed, at 1e-6, 1e-9 and
1e-12, it builds 147, 147 and 150 bodies, and all 444 pass a validity
gate with the right volume. What differs by operand order is only
whether a cell builds:

- "both caps, B's past the station, 1 zero off": A-first builds, B-first
  escalates, at 1e-6 and at 1e-12.
- "both caps, 1 zero off" at 1e-6: the B-first cells end in a fault the
  row does not type,
  `Join(Euler(DescriptionUncertified { EndpointStart, carrier_endpoint_start }))`,
  where the row expects a typed refusal or a body.
- At 0.3·√escalate, at 1e-6, two poses still answer by order: "the rim's
  vertex beyond B's cap" refuses `B ∩ A`, and "the partner's seam"
  refuses `B ∩ A` and `A ∖ B`; in both `A ∩ B` builds. At 1e-9 and
  1e-12 the poses at 0.3 and at 1·√escalate build in all six cells.

So the fix is to make the B-first reading reach what the A-first one
does, or to type the refusal both ways. Neither is a soundness repair.
