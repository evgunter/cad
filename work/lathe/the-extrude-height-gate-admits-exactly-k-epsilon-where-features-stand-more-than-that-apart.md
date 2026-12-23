---
id: the-extrude-height-gate-admits-exactly-k-epsilon-where-features-stand-more-than-that-apart
kind: issue
title: The extrude height gate admits a height of exactly K·ε, where two parts of a boundary stand apart only past K·ε
status: open
opened: 2026-12-22
priority: P3
cost: E
refs: [tier3-never-checks-a-planar-loop-is-simple]
---

The extrude's direction gate admits a normal component "definitely
nonzero (at least `K·ε`)" (`crates/sweep/src/extrude.rs`,
`Extrusion::Vector`'s doc). DESIGN `[verdicts]` calls a length definite
*above* `K·ε`, and two parts of one face's boundary stand apart only past
it. An extrusion of height exactly `K·ε` therefore builds side walls
whose two rims stand at the band's edge, and tier 3's self-meeting arm
(check 9, `crates/topo/src/loop_crossing.rs`) reads those rims against
each other: whether the body finishes then turns on the last bit of one
distance.

Witness: `sweep` `review_blend_k_rk_probes`, whose first cut under the
earlier arm (PR 9602) read `RKPROBE extrude=Err` at `K·ε`.

What would close it: the gate asks for more than `K·ε`, in the reading
and in the doc, and a row builds a height one step past it and refuses
one exactly at it.
