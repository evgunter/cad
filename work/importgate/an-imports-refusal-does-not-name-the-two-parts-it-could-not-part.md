---
id: an-imports-refusal-does-not-name-the-two-parts-it-could-not-part
kind: issue
title: An import refused for two parts that could not be shown apart does not say which two
status: open
priority: P3
cost: C
opened: 2026-12-26
---

Where an assembly's solids refuse at the last gate (`crates/step-import/src/lib.rs`,
`gate3`), the error is `StepImportError::TierInvalid` with `solid: None`, and it
says "the assembled body". Each finding of the check between two solids then
reads "two faces of different parts can be neither examined nor cleared: …"
(`crates/topo/src/validate.rs`, `ValidationError::CensusUndecidable`). The two
faces are in the finding as keys. The text names neither the faces nor the two
parts, so in a file of many parts the reader cannot tell which pair to move.

`gate3` holds each solid's place in the file (`instance`), and
`topo::census_uncleared_solids` gives a finding's two solids, so the
`MANIFOLD_SOLID_BREP` ids that a solid's own refusal already prints
("solid #41, asked about on its own") can be found for both.

**Done** when such a refusal names the two solids by their ids in the file, and
a test of two parts 12ε apart along an axis holds the text.
