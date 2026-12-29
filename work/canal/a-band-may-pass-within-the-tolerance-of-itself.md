---
id: a-band-may-pass-within-the-tolerance-of-itself
kind: issue
title: A fillet's band that passes within the tolerance of itself, without touching, is accepted, and no gate reads it yet
status: open
opened: 2026-12-29
priority: P3
cost: M
refs: [a-grown-bands-far-parts-are-not-read-against-each-other, the-at-rest-gate-certifies-embedding]
---

`crates/geom-brep/src/growth/apart.rs` shows that a closed edge's band does
not touch itself: each of its tests is of a sign. `docs/DESIGN.md`
`[verdicts.apart]` takes two things for apart where the distance between them
is past the band, so a band that comes within ε of a far part of itself is
accepted there and is not shown apart.

Nothing later refuses it today. Tier 3 reads no face against itself
(`crates/topo/src/validate.rs`, "What tier 3 does NOT yet check"), and the
certificate that does so is built and is asked by no gate
(`crates/topo/README.md`, "The embedding question";
`the-at-rest-gate-certifies-embedding`).

No edge is known whose band comes near a far part of itself before it folds.
For most pairs of supports the argument shows that the first touch is
impossible, and says nothing of how near the band comes.

## Done when

The at-rest gate reads a blended body's band against itself, or the growth
shows its far parts more than the band apart.
