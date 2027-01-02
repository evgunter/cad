---
id: parts-that-nearly-coincide-over-a-box-cost-a-minute-and-a-half-to-leave-undecided
kind: issue
title: Two pins that coincide at the nominal and slide apart over the box take 90 s of a leaf to be left undecided
status: open
opened: 2026-12-27
priority: P2
cost: M
---

The tour's one-link chain (`demos/tour/src/chain.rs`), whose tip pin and target pin are one place at the nominal, its assembly
finished at its own node. One evaluation at `Sym<Interval>`, ε 1e-9:

| joint angle, rad | time | left open |
|---|---|---|
| ± 3e-8 | 6.1 s | 0 |
| ± 3e-5 | 92 s | 184 |
| 0.01 to 0.02 | 4.7 s | 51 |

The answer is right: the members on either side of the nominal are not one shape. What is wrong is the price, since a drive
pays it at every leaf that holds the nominal and refuses each. Which walk spends it was not looked into; 80 of the 184 are
`SpanRead::On`.
