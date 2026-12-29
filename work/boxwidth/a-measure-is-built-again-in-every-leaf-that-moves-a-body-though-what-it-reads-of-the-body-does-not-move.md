---
id: a-measure-is-built-again-in-every-leaf-that-moves-a-body-though-what-it-reads-of-the-body-does-not-move
kind: issue
title: A measure is built again in every leaf that moves a body it reads, though what it reads of the body does not move: a tenth of the tour's leaf time
status: open
opened: 2026-12-06
priority: P2
cost: M
design: true
refs: [7850]
---


Found by M24a (probe lane 4, 2026-12-06; `probe/M24-REPORT.md` on `boxfinish/probe-4` at `7ad15666a3`), measuring what a drive still builds per leaf with the node store (PR 7850) on main.

## What

On the tour's first drive (the two-hole plate study, `demos/tour/src/plate.rs`, the Measure of the hole walls' axis distance, node 87) the Measure is built in 1,004 of 1,023 replays and has 19 distinct results (equal payload, log and record hashes). Its store key differs between those builds in the hole bodies' content and naming (the holes' radii move, so the bodies differ) and in the brackets of `hole_a_r` and `hole_b_r` (918 builds differ in both, 76 in the first, 10 in the second). `half_spacing`'s bracket is equal across them, and the axis distance reads no radius. Cost: 2.80 s of 27.6 s summed leaf time on main (10 %), 3.37 s of 68.0 s with the box arm off (5 %). The Assertion on it (node 91) is built 657 times under keys that differ only in the radii's brackets (0.16 s).

A node's key is its inputs' content. A Measure reads a part of a body (here two axes), and the key cannot say that the part it reads did not move when the body did.

## What needs deciding (design)

What a node that reads part of an input is keyed by: the input whole (today), or what it reads of it (a projection that is itself a keyed result: the axis as a node of its own, a read set recorded on the first build and compared, or a finer document graph). The same shape may hold for other readers of a body (an Assertion on a Measure; a Place reading a frame); M24a measured small repeats at Extrude (17,131 builds equal to a held result, 0.19 s), Place (62, 0.31 s) and Profile (about 100, 0.02 s).

## Price

P2 (cost, no wrong answer), M, with a design question first. Whoever takes it measures first which node kinds repeat on the corpus beyond the tour.

Signed: (BOXFINISH orchestrator)
