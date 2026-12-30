---
id: a-stack-of-rods-and-thirds-refuses-one-order-that-main-built
kind: issue
title: One order of ten of a rod, three thirds, a rod and a post refuses its names, and main built it before PR 11252
status: open
opened: 2026-12-30
priority: P1
cost: M
---

## Witness

Scene `stack105_3` of `review-probes/walls-11252/gen.py stack 110`, at
`0c77b781e58` on the branch `doors/lists-keep-their-entries-review`. All about one
axis, of radius 1, in one general pose: a rod `a`; three thirds `B`, `bu`, `bv` of
a rod, which overlap `a` by 0.3 in height and start at another angle; a rod `c` on
the thirds; and a post `p` through the walls. The union in the order
`bu, a, bv, B, p, c` refuses:

> one member edge meets no face at a union vertex no seam reaches

Main `bcaaa285ac2` builds that order. Of the ten orders that the review ran, main
builds three and PR 11252 eight, this one not among them.


## Why

It is the refusal of
`work/borders/two-rods-on-one-axis-whose-circles-start-apart-refuse-their-union-as-a-kernel-bug.md`,
which main gives for the two rods alone: a member's own seam ends in the middle of
another member's wall, and the two walls are one face. Since PR 11252 a wall whose
members overlap is one face in more orders, and this one is such an order. Not
traced further.

## Done when

That row is cured, and this scene builds in all of its orders, with one table.
