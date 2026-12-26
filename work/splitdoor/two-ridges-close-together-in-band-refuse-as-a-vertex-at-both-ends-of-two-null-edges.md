---
id: two-ridges-close-together-in-band-refuse-as-a-vertex-at-both-ends-of-two-null-edges
kind: issue
title: A pyramid with two ridges close together, in band over a plate's corner, refuses as a kernel fault: a vertex is the In end of one null edge and the Out end of another
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the review of PR 11515, and not of its making. Untraced.

A pyramid whose apex has two ridges close together stands in band over a plate's top, beside a corner of the plate's outline. Every operation refuses as

    ClassificationInvariant { what: "a vertex at a shared point is the In end of one null edge and the Out end of another" }

which `crates/topo/src/boolean/insert.rs` `mint_directed` raises, checking the null edges that it mints at one vertex. It is the kind for a kernel fault, on input that is only near the band.

**The pose.** `f68p00018` of `analysis/splitdoor/germ-in-band/review_battery.rs`, at ε 1e-6, 1e-9 and 1.37e-12: all four operations. Put the file in `crates/topo/examples/`, build it with `--features test-support`, and run it with `ONLY=f68p00018 N=20`. `DUMP=1` prints the two bodies' corners. `f47p00007` is another, at 1e-9 alone.

**How often.** Of the review's 432 operations at 1e-9 that main ends in the two faults which PR 11515 cures, 10 come to this one. In 28,591 operations of the same battery (`N=200`, `SEED=1`) 39 do, over ten poses, all of them pyramids (tool kinds 7 and 8 there).

**What is known.** Main raises it, and `Join(UnpairedLooseEnds)`, on other poses of the family that have no tie between two germs (the review's finding). So it is an older cause, which the tie stood in front of, and not one that the edge's order makes.

To do: trace the pose to where a reading first goes wrong.
