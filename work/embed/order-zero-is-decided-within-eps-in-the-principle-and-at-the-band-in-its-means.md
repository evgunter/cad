---
id: order-zero-is-decided-within-eps-in-the-principle-and-at-the-band-in-its-means
kind: issue
title: Order zero is decided within ε in the principle and at the band in its means; which level decides is Ev's
status: open
opened: 2026-12-20
priority: P2
cost: E
design: true
---


## Finding (2026-12-20)

All three designers of the moving-corner fork (rounds 4–6, on `analysis/design-fork/embed-moving-corner`) raised it independently. It predates the fork.

The two levels:
- **The principle.** `docs/DESIGN.md` `[topology.tiers]` (≈1112–1131) holds the lower orders' crossing "bounded as one distance and decided within ε", and for order zero "where its offset is decided within ε".
- **The means.** "Today's means" for order zero (≈1128–1131), the gate's check 5 (planar-boundary containment, `crates/topo/src/validate.rs` ≈9124) and check 3 (planar point incidence, ≈8970) decide at the **band**, K·ε.

Until now the two levels have not decided different outcomes. The moving-corner unit composes recorded residuals as a fallback, with decision kinds: an identity counts 0, a value its upper end, a band pass the band. The sum is decided at the read's level, so which level "the read's level" is now decides outcomes.

## The question for Ev

Is order zero's offset decided within ε, as the principle says, or at the band, as the means and the gate's checks do? If it is decided at the band, the principle's words change. If it is decided within ε, checks 3 and 5 and the order-zero means tighten.

Provenance of the principle text:
- PR 8533, decision 4 (Ev, 2026-12-06): "Rejected: holding the sum within ε … which spends the edge's ε a second time".
- `[ev]` PR 8624 (Ev: "sounds good!").
- PR 9439 (Ev: "yes, good catch!"), which made the vertex's offset order zero.

This goes to Ev as an `[ev]` PR on the clause, after the designer pass the fork protocol asks for.
