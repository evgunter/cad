---
id: a-body-met-with-itself-takes-twice-as-long-since-its-lines-are-placed-in-its-large-faces
kind: issue
title: A body met with itself takes about twice as long since a shell on the other's is asked beside every line
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Since PR 11872**, a shell of which no point says a side is asked beside its lines (`shell_witness::beside_edges`). One
that is on the other's stops at none of them, so it pays for all.

**The document**: a comb, met with itself. A prism over `z` 0 to 1 with `n` triangular teeth on a flat top, a metre apart
and half a metre wide. `f64`, default ε, optimised at level 1, six runs each:

| teeth | faces | operation | main 13a85d357f | PR 11872 |
|---|---|---|---|---|
| 100 | 306 | ∪ | 0.95 to 1.31 s | 1.67 to 2.00 s |
| 100 | 306 | ∩ | 1.07 to 1.42 s | 1.69 to 1.88 s |
| 200 | 606 | ∪ | 3.25 to 4.07 s | 5.99 to 6.81 s |
| 200 | 606 | ∩ | 3.26 to 3.79 s | 6.00 to 7.60 s |

The review of that PR measured the same on a comb of 404 and 804 faces. Two bodies that differ pay nothing that shows.

**Where it goes** (45 stacks of the union at 200 teeth, sampled): `beside_line` is in 21 of them, in about equal parts
placing a riding edge's middle in the shell's face (`placed_in`) and finding the sheets that hold a middle
(`sheets_at`). Both place the point in the comb's two ends, whose outlines have as many edges as there are lines.

**Tried, and no help**: asking lines only of the settled pairs that share area (1.72 to 1.81 s at 100 teeth). The pairs
that only touch are many, and their edges are few.

**What may help**: one placement for a riding edge's two sides, which are read apart today; and a point in a face's
outline found by the edges near it.

**Done when** the comb with itself takes no more than a quarter over what it took.
