---
id: a-ray-asks-the-gap-of-an-edge-its-start-or-its-span-then-drops
kind: issue
title: a ray asks the gap of an edge that its start or its span then drops
status: open
opened: 2026-12-24
priority: P1
cost: E
---


## The finding

`solid_contain::edge_meets` asks each crossed line edge's gap first, and
drops the edge afterwards where the ray's start lies past it or the lines
come closest past its end. A gap that straddles K·ε is logged and then
dropped with the edge, so an answering ray keeps an escalation of a
reading that its answer never used, and the leaf bisects. Never a wrong
certificate.

## Measured (2026-12-24, the band-reading lane, PR 10504)

Escalations beside an answer of the reader door, over four of
`editor-core`'s driven documents (the pocketed cut, the tilted cut at its
narrow widths and where it reaches the subtract, and the cut whose ray
passes an edge in band), counting the attempts that answered over one:

| the order | attempts | what they held |
|---|---|---|
| the gap first (the tree) | 96 | `Edge` 102, `Advance` 24, `EdgeSpan` 12 |
| the two filters first, as they log today | 356 | `EdgeSpan` 675, `Advance` 44 |
| the two filters first, read off the record | 0 | |

The gaps are enclosures such as `[0, 0.35]`: a box's edge that the ray
passes nowhere near its span. The filters first and logged is worse than
the tree, since every crossed edge is then asked where it is passed: the
cut whose ray passes an edge in band, which certifies in one leaf, runs
out of its budget.

## The fix

`edge_meets` reads the span through `k_stats::one_sided` since PR 10499.
Read the start through it too (`edge_gap::start`, which
`curved_edges::fold` also reads), and ask the gap after both. The third
measurement dropped those readings outright, and in the last two a test
stopped at its first moved pin, so they count what ran before it: the
none is a lower bound.

Beside it, and of the same kind:
`the-reach-margin-of-a-met-edges-root-sets-a-ray-aside-where-not-shown-would-do`.
