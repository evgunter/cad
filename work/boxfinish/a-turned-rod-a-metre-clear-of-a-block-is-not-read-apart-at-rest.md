---
id: a-turned-rod-a-metre-clear-of-a-block-is-not-read-apart-at-rest
kind: issue
title: A rod and a block turned together and a metre apart build as one body that its own check cannot read apart
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [census-backstop-clears-a-curved-pair-only-along-world-axes]
---


Found by the review of PR 11972 (hunt seed 9). Measured there, `f64`, ε 1e-9; the
review found the same on main at 963c9442c06.

A rod of radius 1 about `z`, from −2.5 to −1, turned 1.3 about its own axis. A block
over it, `x` from −0.150564 to 0.5709888, `y` from −1.1538555 to 1.0135088, `z` from
0 to 1. Both turned 0.7 about `x` and moved by (1, 2, 3). They are 1 apart. The
union builds and holds two solids, and `topo::validate_pseudomanifold` on it with
its own contacts refuses: `CensusUndecidable` between a face of each, "a curved face
of one is within reach of the other", and so between the two solids.

| gap | rod turned 1.3 about its axis | rod not turned |
| --- | --- | --- |
| 1 | refuses | passes |
| 1.2 | refuses | not run |
| 1.5 | passes | not run |
| 2 | passes | passes |

At a gap of 1 the same two solids pass when neither is turned about `x`. So a legal
result is refused as an operand of the next operation by how it stands.
`census-backstop-clears-a-curved-pair-only-along-world-axes` (closed) was this fault
for other pairs; which direction this one lacks has not been read.

**What to build.** The pair is read apart along a direction that turns with it: here
the rod's axis, or the block face's normal, along which they are 1 apart.

**Done** when the two pass at rest at each turn at any gap past the band's own.
