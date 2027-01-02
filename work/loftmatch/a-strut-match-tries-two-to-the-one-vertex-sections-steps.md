---
id: a-strut-match-tries-two-to-the-one-vertex-sections-steps
kind: issue
title: A loft's strut match allocates two to the power of its one-vertex sections before it reports the walls undecided
status: closed
opened: 2026-12-25
priority: P3
cost: E
closed: 2026-12-26
pr: 11335
branch: loftmatch/door-refusals
---

`Orders::steps` (`crates/sweep/src/strut.rs:1127`) lists every way to go on to the next strut as a cross product over the sections. A section whose loop has one vertex may stay at it or go once round to it, so each such section doubles the list, and the list is built whole before any of it is tried.

The state that shows it: a loft of `m` sections whose loop is one circle (one vertex each) and one section where two struts end apart, matched by two struts (`LoftMatch::Struts`), each ending at vertex 0 of every circle. The first `onward` of `Orders::search` (`strut.rs:1161`) calls `steps` once and gets `2^m` vectors of `m + 1` places. The answer needs two of them: any two orders make it `Found::Several`, which is `MatchError::WallsUndecided`. At `m` = 25 that is 33 million vectors, several gigabytes, before a refusal whose text tells the author to end the struts apart on the circles.

Found by inspection and not run. The closing step of the search had the same product, where one strut through a stack of circles, a match that builds, paid it. It now reads each section by itself (`Orders::may`), and the 64-circle case in `sections_order_the_struts_that_others_hold_at_one_point` holds it.

A fix for this one: yield the ways lazily, so the search stops at its second order. Whether the depth-first search then still backtracks through many of them, where the order fails further on (`Found::None`), wants checking: two choices of one one-vertex section that both fail are explored apart. Reading the one-vertex sections aside from the others settles both, since such a section constrains no order: with two or more struts it allows each order in one way for each place its step round can fall, so any order at all is already `Several`.

## Closed

PR 11335. The search reads the one-vertex sections aside: each stays at its
point and goes round at the close, and beside two struts or more one order of
the other sections is `Several` (`Orders::search`). The argument above holds,
and the refusal of a crossing keeps its answer too. As it was, 21 circles took
1.2 GB. `struts_the_sections_do_not_order_refuse` holds 64, for an order that
fits and for one that crosses.

Left: `a-strut-match-that-crosses-tries-every-order-of-the-struts-at-one-point`,
which is the same search over the struts' own order.
