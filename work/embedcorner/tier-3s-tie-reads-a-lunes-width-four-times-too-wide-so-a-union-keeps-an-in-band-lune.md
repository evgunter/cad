---
id: tier-3s-tie-reads-a-lunes-width-four-times-too-wide-so-a-union-keeps-an-in-band-lune
kind: issue
title: Tier 3's per-vertex tie reads a lune's width as 2d² where it is d²/2, so a union whose cap lune is in band (one cap 1e-4 off a node) builds and passes the gate
status: closed
pr: 8281
opened: 2026-12-04
priority: P1
cost: M
refs: [a-rim-fifteen-zeros-off-a-node-ties-two-rims-at-higher-order-and-the-union-ends-result-invalid, a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner]
branch: embedcorner/lune-width
closed: 2026-12-05
---


Filed 2026-12-04 by the EMBEDCORNER orchestrator. Both designers of the rim-near-a-node fork found it independently (`design/rim-near-a-node.md` on `embedcorner/design-rim-near-a-node-a` at `8482673601` and `-b` at `b02ed9c129`). It was probed on main, not committed.

## Finding

In `crates/sweep/tests/bisector_nodes.rs`'s one-cap pose, B's cap stands `d` off A's axis. Its rim crosses A's wall twice, `2d` apart, and between the crossings it stands `d²/2` off the wall. A union keeps that piece of the cap: a lune between the rim arc (curvature 1) and the line where the cap plane cuts A's wall.

Tier 3 (`tied_vertex::settle`) reads each of the lune's two vertices alone. It levers the parting at the tie's arm, the line's whole length `2d`, so it reads the sagitta ½·κ_rel·(2d)² = 2d². The lune is a two-vertex shape that closes again at its far end, so its width is ½·κ·d², which is 4× less.

**Witness:** `d` = 1·√escalate (1e-4, the row's `1.0·root` offset). Every cell the designers ran (∪ both orders, B ∖ A, A ∩ B, A ∖ B) builds. The union keeps a cap lune 5e-9 wide, which is in band (K·ε = 1e-8), and the gate passes it, against `[coincidence.booleans]` ("its result holds no in-band pair").

`a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it` puts the honest edge at `√(2·c·Kε)`, `c > 1`, which agrees with the true width.

## Not measured

- Other poses, `B ∩ A`, other ε rows.
- Whether the embedding question should refuse it, since the rim arc lies within band of A's wall along the lune's interior.

## Relation

The rim-near-a-node fork (the parent row in `refs`) decides where such a width is read. Designer B's answer reads it at the boolean's construction, which would close this row too. This row may also join the lens row, the other two-vertex shape that a per-vertex reading misses.
