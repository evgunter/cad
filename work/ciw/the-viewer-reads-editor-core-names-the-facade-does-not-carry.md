---
id: the-viewer-reads-editor-core-names-the-facade-does-not-carry
kind: issue
title: The viewer reads editor-core names the façade does not carry, against its manifest's 'ONLY door'
status: open
opened: 2026-12-17
---


Found by PR 9505's designers. Filed, not decided.

`crates/viewer/Cargo.toml:14` says the authoring façade is "the ONLY door
this crate uses to reach the kernel". The same manifest also holds a
direct `editor-core` edge (`crates/viewer/Cargo.toml:37`), and its
stanza argues that edge for one type the façade does not carry
(`Rgba8`). Through that edge the viewer's production source reaches
twelve `editor-core` names the façade does not carry. Since the façade
gate (`scripts/gates/facade-carries-every-root-export.sh`), each is
spelled by its module path:

- `appearance::Rgba8`: `crates/viewer/src/app.rs:53`, `crates/viewer/src/theme.rs:64`
- `names::{EntityRef, EntityKey}`:
  - `crates/viewer/src/session.rs:1633`
  - `crates/viewer/src/pickindex.rs:2080`, `:3839`, `:4149`
  - `crates/viewer/src/idpass.rs:722`
  - `crates/viewer/src/test_support.rs:803`
- `resolve::{Diagnosis, RecipeEditRef, VerdictFlip}`, `drive::{Turn, FlipEvidence}`: `crates/viewer/src/pane/properties.rs:3997`, `:4144`; `crates/viewer/src/session/select.rs:687`
- `witness::{WitnessBifurcation, BifurcationKind, BranchMarginEvidence, WitnessAge}`: `crates/viewer/src/session/range.rs:707`–`728`

The designers counted 13, and the count depends on how a `use` group is
read. Beyond these names, the viewer reads other `editor_core` modules
directly (`crates/viewer/src/pickindex.rs:76`, `:89`;
`crates/viewer/src/placement.rs:130`–`132`).

The question is which of these holds:

- the manifest's sentence is stale, and the direct edge is the viewer's
  standing second door with a stated scope; or
- each of these reads belongs on the façade, or behind a door it
  carries.

The answer decides whether the arena-key types (`EntityRef`,
`EntityKey`) may cross into a façade consumer at all, which is LB13's
question.
