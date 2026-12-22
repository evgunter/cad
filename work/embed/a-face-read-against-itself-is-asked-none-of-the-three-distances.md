---
id: a-face-read-against-itself-is-asked-none-of-the-three-distances
kind: issue
title: A face read against itself is asked none of the three distances beside what it shares with itself; the clause's heading covers it and has no literal reading there
status: open
opened: 2026-12-20
priority: P3
cost: M
design: true
refs: [the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band]
---


Found by the rest-of-an-edge lane's measure-first answer (2026-12-20). A flag, not a measured defect.

`[topology.tiers]`'s paragraph "Faces that meet, and a face read against itself" asks its three distances of "the other face". The asks run only where `x.face != y.face` (`crates/topo/src/clearance.rs:2665`). For a face read against itself, the other face is itself, and its boundary is at distance 0 from itself, so the clause has no literal reading there.

What a face read against itself is asked beside what it shares with itself (a seam, a pole, a collapsed side) is today the walk's alone. `a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate` is one instance.

**Done when.** The clause says what a self pair is asked beside what it shares with itself (or that it is asked none of the three and why), and the code matches it.
