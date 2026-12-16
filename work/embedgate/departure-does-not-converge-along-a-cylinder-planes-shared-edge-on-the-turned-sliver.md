---
id: departure-does-not-converge-along-a-cylinder-planes-shared-edge-on-the-turned-sliver
kind: issue
title: Departure does not converge along edge 14 of the turned sliver's window pair (0, 2): cells at about 0.2 of the local wedge still split at depth 40-49
status: open
opened: 2026-12-16
priority: P1
cost: M
---


## Finding

On the turned sliver (`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs`, `POSES[0]`, ψ = 1e-5), the at-rest gate's clearance walk spends all its work on one window pair, `(0, 2)`. Face 0 is the cylinder face, one face across θ = 0. Face 2 is the cutting plane. Both are bounded by edge 14, the shared ellipse.

The walk's departure certificate (`clearance.rs`'s `certify_pair_in` → `departure`) does not converge along edge 14.
- The two Opus designers sampled 678 cells of that pair at depth 40–49 (`log.md`, 2026-12-16 21:35Z and 21:38Z).
- Cells at a median of 0.22 α of the local wedge still split, where α is the angle between the two faces at the edge. A departure that works should certify a cell by about α/2.
- This holds on both branches of the edge and away from the cut, so it is not the seam's wrap. Since face 0 is one face across θ = 0, the pair has no mirror pair: `(1, 2)` is not its mirror.

So the pair's task count grows with depth instead of levelling off. With defect 1 fixed (`a-carriers-point-walk-levers-every-piece-at-the-whole-carriers-top-speed`), the sliver refuses at `Budget{Pairs}` after 112,271 tasks, in about 6 minutes. The largest valid face pair over the census' 15 slowest valid bodies is 99,293 tasks (`the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver`'s spec). The budget therefore separates them only narrowly, and only because the sliver is slow.

Undiagnosed. Two leads:
- separator 1's `implicit_of`;
- the cylinder's presentation, since the plane's implicit is one-signed on face 0.

## What closes it

First, a diagnosis: at one depth-40 cell of pair `(0, 2)` near z ≈ 0.1, log which departure separators the pair tries and why each fails. Report that before any fix.

Then either:
- departure certifies such cells by about α/2, and the sliver's pair `(0, 2)` levels off in depth, pinned by its task count; or
- a ruling that this growth is honest L/α work (a separate completeness fork), with the row closed into that.
