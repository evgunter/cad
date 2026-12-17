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

## Diagnosis (2026-12-17)

One depth-40 task of pair `(0, 2)` near z ≈ 0.09 was traced on the sliver at `POSES[0]`, with defect 1's fix (PR 9532) and PR 9521, and temporary tracing in `first_order` and `parts` that is not kept.
- The cylinder face's cell is u (0.00115, 0.00153), v (0.0898, 0.0903).
- The faces are `FaceKey(3v1)` (the cylinder) and `FaceKey(9v3)` (the plane), near edge 14, which tier 3 classes `Crease(Convex)`.
- Both faces are presented, each with one piece whose zero is a curve along edge 14. Neither is stuck.

What each separator did:
- **Separator 1, each carrier against the other face** (`crates/topo/src/injective.rs`, `first_order`). Both sign the other face's piece definitely, at a sine of about 1e-5, which is α ≈ ψ. Then `parts` is undecided for both:
  - the sum of sines is 9.97e-6 to 1.0e-5, and `Psi::lipschitz` is 1;
  - `extent_of` is **1.0e-5 m**, the narrower face's run from edge 14, which is the sliver's own width (about tan ψ);
  - the levered margin is about **1e-10**, against the band's zero of 1e-9 and escalate of 1e-8.
- **Separator 2, the plane through the edge:** `read_apart` false, levered at the same extent.
- **Separator 3, the graphs, and the tie:** false.

The outcome is `Split { arm: Departure, shared: Edge(14) }`.

**Why it does not converge.** `extent_of` is the pair's constant, tier 3's run from the edge ("never the cell's own extent"), so the margin does not grow as the cells shrink. The sines are bounded by the dihedral in every cell. So every separator's margin stays at about α · run ≈ 1e-10, under the band, at every depth, and the pair splits until the pair budget runs out.

The sliver's faces open by less than ε over their run, so the gate's rule cannot certify it, and the honest verdict is a refusal. **The defect is that the walk splits a pair whose margins are bounded under the band, instead of refusing it at once.** It is not a separator reading the pair wrong. At ψ = 1e-3, α · run would be about 1e-6, well past the band.

Fix options, put to the orchestrator for a ruling:
- **A.** `parts` returns "never" where the margin is decided within the band. That needs the sines' bound over the whole pair, not over the cell.
- **B.** A pair-level check before the walk: a crease whose α_max · run is under the band refuses whole.
- **C.** No change, and leave the bound to the decision wall.
