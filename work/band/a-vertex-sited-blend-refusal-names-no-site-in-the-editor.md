---
id: a-vertex-sited-blend-refusal-names-no-site-in-the-editor
kind: issue
title: A blend refusal sited at a vertex names no site in the editor: BlendError::edge() is None for it
status: closed
opened: 2026-11-12
closed: 2026-12-24
priority: P2
cost: E
---


Found by the UnbuiltEnd designers (2026-11-12).

The editor reads one thing from a blend refusal: `BlendError::edge()`, which becomes `NodeErrorKind::Blend.edge` (`crates/editor-core/src/eval/wire.rs`). It is `None` for every vertex-sited refusal, so seven of the eight `UnbuiltEnd` tags reach the user with no site named. That is every corner refusal today. The viewer only matches the variant (`crates/viewer/src/nodes.rs`).

The fix is a vertex name on `NodeErrorKind::Blend`, or a site enum (edge | vertex), so the editor can say "refused at <vertex>". It lands after the vocabulary cut, whose payloads carry the vertex.
- 2026-11-17 — bracket step 3, cut 3 (`band/bracket-end-vocabulary`): `BlendError::edge()` now names the run-out's unrequested edge, the feet-crossing edge and the oblique mixed corner's odd edge. The other six `UnbuiltEnd` tags carry only their vertex, so the row stands for them.

## Closed (2026-12-24, tracker clean-up): fixed

`BlendError::site` (`crates/sweep/src/blend/mod.rs`) cites the vertex for each vertex-sited `UnbuiltEnd` and for a joint's escalation, and `NodeErrorKind::Blend` (`crates/editor-core/src/eval/mod.rs`) carries a `Site` of every face, edge and vertex cited, in the operand's names. The old `edge` field is gone.
