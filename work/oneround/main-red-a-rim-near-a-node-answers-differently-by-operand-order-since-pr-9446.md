---
id: main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446
kind: issue
title: Main red (slow set): bisector_nodes' rim near a node answers differently in the two operand orders since PR 9446
status: open
opened: 2026-12-22
priority: P1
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
