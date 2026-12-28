---
id: departure-does-not-converge-along-a-cylinder-planes-shared-edge-on-the-turned-sliver
kind: issue
title: "The departure arm levers a pair's parting by the pair's run (`parts` at `extent_of`), so the turned sliver's cylinder-plane pair, valid and 1e4 ε thick, is never certified and splits to the budget"
status: parked
blocked_on: [8408]
opened: 2026-12-16
priority: P3
cost: M
---

## Finding

On the turned sliver (`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs`, `POSES[0]`, ψ = 1e-5), the at-rest gate's clearance walk never certifies window pair `(0, 2)`.
- The pair is `FaceKey(3v1)`, the cylinder, one face across θ = 0, and `FaceKey(9v3)`, the cutting plane. They share edge 14, an ellipse that tier 3 classes `Crease(Convex)`.
- Every cell splits until the question refuses `Budget{Pairs}`, after 105–112k tasks and about 5 minutes (with PR 9532's per-piece walk).
- **The sliver is valid.** It is about 1e-5 m thick, about 1e4 ε, a body `[topology.census]` calls legal. So the refusal is a lost certificate, not a reading of an invalid body.

## The trace (2026-12-17)

One depth-40 task of the pair near z ≈ 0.09 was traced with temporary tracing in `first_order` and `parts` (`crates/topo/src/injective.rs`), on the gate with PRs 9521 and 9532.
- The cylinder face's cell is u (0.00115, 0.00153), v (0.0898, 0.0903).
- Both faces are presented, each with one piece whose zero is a curve along edge 14, and neither is stuck.
- **Separator 1, each carrier against the other face:** both sign the other face's piece definitely Negative, at a sine of about 1e-5. Then `parts` is undecided for both:
  - the sum of sines is 9.97e-6 to 1.0e-5, and `Psi::lipschitz` is 1;
  - `extent_of` is 1.0e-5 m;
  - the levered margin, `Margin::levered(sum · lip, extent)`, is about **1e-10**, against the band's zero of 1e-9.
- **The plane through the edge:** `read_apart` is false, levered at the same extent. The graphs and the tie are false too.
- The outcome is `Split { arm: Departure, shared: Edge(14) }`, and nothing in it changes with depth.

## Why: two loose lower bounds, multiplied by the run lever

Two Opus designers reconciled this on 2026-12-17.
1. **The sine is read across the wrong column.** `present_curved` takes the steep edge as a graph over U, so `sign_on` reads the rate along V, which is about sin ψ = 1e-5. The true dihedral at z = 0.09 is about 1.34e-3, some 134× more, and that column choice does not change with depth.
2. **The run is read off a fixed 64-piece locus.** `extent_of`'s 1e-5 m comes from `Locus::Pieces`' fixed 64 pieces on an ellipse whose semi-major axis is about 1e5 m. The true run is about 4.47e-3 m.
3. **The lever itself is the defect.** `parts` decides on `Margin::levered(sum · lip, extent_of(..))`, a rate multiplied by a per-pair length. Ratified `[topology.tiers]` (Ev, PRs 8452, 8533 and 8608) says no rate is multiplied by a length.
   - `embed/no-run-gate` (head `72682e4ba2`) removes the lever: the carrier arm reads the sign alone.
   - On the traced cell, both carriers sign the other face definitely, so the arm would certify it at once.
   - `embed/no-run-gate` waits on `embed/near-run`, PR 8408 (open).
   - Two other sites still lever by a per-pair length: `curves_off` at `extent_of` (`injective.rs`, `Margin::sagitta(kappa, extent)`), and `tied_apart`'s `parts(.., Some(tie.arm), ..)` (`injective.rs:2364`).

A pair-level refusal of the cell or the pair (options A and B of the first diagnosis) is rejected: it would refuse a valid body and give it a false recourse.

## Measured against `embed/no-run-gate` (2026-12-17, scratch)

The prediction was that the sliver certifies once the lever is gone. It does not. The run merged `origin/embedgate/gate` (`6bc43d82cb`), PR 9532, PR 9521 and `origin/embed/no-run-gate` (`72682e4ba2`), never pushed.
- `a_rigid_turn_keeps_a_slivers_volume` is still red, VACUOUS, "turned slivers {split refused: 8}". It ends in 237 s, against 1,345 s with PRs 9532 and 9521 alone.
- Every pose's split now refuses at once at its finish, on the **Below** side (the large remainder, not the sliver), with no budget refusal:
  `ResultNotAtRest { side: Below, findings: [EmbeddingUncertified { refusal: Uncertified { a: FaceKey(2v1) or FaceKey(3v1), b: FaceKey(8v1), shared: Vertex(1v1 or 5v1), arm: Departure }, width: Cell }] }`.
  That is a cylinder face against the cut face, at a single shared vertex. It holds at ψ = 1e-3 and 1e-4 too.
- **Caveat.** The merge conflicted in `injective.rs`, where the gate has restructured `parted_at_its_vertex` and `notch_apart` since `no-run-gate` branched. They were resolved by dropping the `extent` arguments. That vertex-parting path is exactly where the new refusal sits, so the resolution may be the cause. Topo's own lib tests did not compile in that merge (`no-run-gate`'s `near_run_bodies` against the gate's `Crossing`).
- The reliable test is `no-run-gate` merged with the gate by its owner.

## What closes it

`embed/no-run-gate` reaches `embedgate/gate`, and the sliver's pair `(0, 2)` certifies, pinned by `a_rigid_turn_keeps_a_slivers_volume` turning its slivers. Until then, the question's decision wall (`CellBudget::Decisions`, PR 9539) bounds the sliver, and `the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver` accepts that refusal meanwhile.

Blocked on `embed/no-run-gate` (`72682e4ba2`), which waits on PR 8408.

## Narrowed (2026-12-24)

The sliver's pair is certified, by another reading than the one this row waits
for: `injective::bows_off` reads the wall across its whole width between its
two shared edges and levers by nothing. All eight poses' splits finish at the
default ε, both sides, pinned by `a_rigid_turn_keeps_a_slivers_volume`.

What is left is the lever itself (`parts` and `curves_off` at `extent_of`),
which `embed/no-run-gate` removes. No body named here waits on it any more.
