---
id: two-line-edges-on-one-segment-are-always-read-as-a-slits
kind: issue
title: Two line edges of one face along one ray at a point are always read as a slit's, whatever the material between them
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found while lifting the reader of where a face's part of a point ends
(`crates/topo/src/link/arc.rs`, `first_back`).

A face's boundary can leave a point along one line edge and come back along
another on the same segment. Either the face goes the whole way round between
them, as at a slit's tip, or it holds nothing between them. The angle does not
say which: `link::face_piece` answers a full turn every time, as it did before
the reader was lifted.

**What it costs today**: no wrong answer is known. The census reads bodies at
rest, where a face that holds nothing between two edges would have no area
there, and a face that covered a direction twice leaves a link that does not
close, which refuses.

**Where it matters**: the Boolean asks the same question of its operands in the
middle of an operation, where the reduction may have parted a slit's two edges
from its tip. The decision
([what a point holds](https://github.com/evgunter/cad/blob/606c565d19e1bd938270b316c536968483d33789/probe/briefs/design/what-a-point-holds-decision.md))
orders the two by the material about their line. It is met there, with the
arcs' second step.
