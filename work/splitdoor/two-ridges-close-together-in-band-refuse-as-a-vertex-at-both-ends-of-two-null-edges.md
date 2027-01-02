---
id: two-ridges-close-together-in-band-refuse-as-a-vertex-at-both-ends-of-two-null-edges
kind: issue
title: A pyramid with two ridges close together, in band over a plate's corner, refuses as a kernel fault
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the review of PR 11515, and not of its making. Untraced.

A pyramid whose apex has two ridges close together stands in band over a plate's top, beside a corner of the plate's outline. Every operation refuses as a `ClassificationInvariant`, the kind for a kernel fault, on input that is only near the band. What it says has changed with main:

| main | what it says | raised by |
|---|---|---|
| `2630c27c998` (2026-12-26) | "a vertex at a shared point is the In end of one null edge and the Out end of another" | `boolean/insert.rs`, `mint_directed` |
| `b5d6abb9d5f` (2027-01-02) | "a face's edges out of a point and back into it do not alternate round it" | `boolean/pinch.rs`, `Pinches::read_point` |

**The pose.** `f68p00018` of `analysis/splitdoor/germ-in-band/review_battery.rs`, at ε 1e-9 by all four operations at either main. Put the file in `crates/topo/examples/`, build it with `--features test-support`, and run it with `ONLY=f68p00018 N=20`. `DUMP=1` prints the two bodies' corners. `f47p00007` is another.

**How often.** At `b5d6abb9d5f`, 516 of the battery's 34,519 operations at 1e-9 (`N=200 SEED=1`), 199 of 13,680 at 1e-6 and 85 of 10,215 at 1.37e-12. All are of its tools with two or more ridges close together (7, 8 and 9). None of them built on the older main: 55 ended as the first message, and the rest refused at other readings or were not asked.

**What is known.** At the older main the fault stood on poses with a tie between two germs and on others without one (the review's finding), so the tie that PR 11515 reads is not its cause. At the newer one it is raised before a sector pair is read.

To do: trace the pose to where a reading first goes wrong. The newer message says that the two vertices at the apex, or the plate's, give one face two edges out with none back between them, which near the band may be only an order that the short edges cannot tell.
