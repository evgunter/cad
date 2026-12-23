---
id: a-junctions-decided-crease-refuses-without-its-margin
kind: issue
title: blend: band_g1's decided crease at a junction refuses UnsupportedChain with no margin
status: open
opened: 2026-12-09
priority: P3
cost: E
---

(VERDICT implementer, from `verdict/blend-payloads`' sweep for decided
blend refusals that drop the margin they classified.)

## What

`crates/sweep/src/blend/battery.rs` `band_g1` classifies the distance
between the two links' ball sections (or, for two chamfer links, their
feet apart) under `fillet3_chain_g1` at the junction, and on a decided
`Positive` or `Negative` sign refuses

```rust
Sign::Positive | Sign::Negative => Err(unbuilt_chain(
    a.edge,
    "the supports crease at a junction, so its two bands share no section",
)),
```

— `BlendError::UnsupportedChain { edge, detail }`, which carries no
number. The decision is in hand (`classify` returns the sign; its
`classify_reported` twin would hand back the reading), so the caller is
told the bands share no section and never by how much: whether the
crease is round-off on a body meant to be tangent there, or a real
corner.

## Why it was not fixed beside its siblings

`UnsupportedChain` is the shared variant of every chain shape the
surgery does not build (`FILLET3_ASSEMBLY_RECOURSE`), raised from many
sites with no margin to give; the sibling the margin belongs with,
`BlendError::ChainNotG1 { vertex, margin, arm }`, carries a different
recourse (`FILLET3_CHAIN_RECOURSE`). Which user situation this
junction is — an assembly the surgery does not build, or a chain that
is not tangent-continuous — is the decision the repair has to make
first, and it moves which recourse the refusal ends in. The two blend
refusals of the same class that had no such question
(`UnbuiltEnd::DependentNormals`, `UnbuiltEnd::FeetCross`) and the
support-pair ones (`PairMiss::NotCoaxial`) carry their
`ClassifiedMargin` since that PR.

## Repair shape

Decide with `classify_reported`, and carry the `ClassifiedMargin`
either on `ChainNotG1` (if the junction is that situation: a vertex
site and the two links' arm) or on a field this arm alone fills; pin
it with a row that reads the reading back off a two-link chain whose
supports crease at the junction.
