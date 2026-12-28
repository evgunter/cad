---
id: a-strut-match-that-crosses-tries-every-order-of-the-struts-at-one-point
kind: issue
title: A strut match that crosses tries every order of the struts that share a point before it refuses
status: open
opened: 2026-12-26
priority: P3
cost: M
---


`Orders::search` (`crates/sweep/src/strut.rs`) goes depth first over the
orders of a loop's struts. Where two sections put the struts apart in orders
that cross, no order fits, and it finds that out once for each order of the
struts that share the point it starts from.

**Measured** (2026-12-26, unoptimized, a throwaway row over `rounds`): a
loop of `k + 4` struts on `k + 2` sections. Two sections hold struts 0 to
`k` at one vertex and the last three at vertices of their own, in crossed
orders. Each of the other `k` holds one of struts 1 to `k` at a vertex of its
own and every other strut at one point, which is what tells those struts
apart.

| k | time to `StrutsCross` |
|---|---|
| 6 | 15 ms |
| 7 | 112 ms |
| 8 | 0.99 s |
| 9 | 9.8 s |

So the work grows as the factorial of `k`. The answer is right, and nobody is
known to have met it: a real match puts most struts apart on most sections.
It is a search with no cap all the same (DESIGN `[failure]`, "Every traversal
is bounded").

**Not a search over the sections' steps.** A section of two points or more
has one way to go on, and a section of a single point orders nothing and is
read aside (`Orders::step_to`). What is left is the order of the struts
alone.

**A way in, not tried:** a section leaves its starting point once, so each
strut that shares a section's starting point is before that or after it, and
two struts apart on a section of three points or more are ordered by it.
Reading those orders pairwise first would find a crossing without a search.
