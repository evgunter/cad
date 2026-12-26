---
id: a-body-is-certified-to-release-along-a-pull-direction
kind: unit
title: A checker certifies that a body releases from a mould along a pull direction (DRAFT-DESIGN DR6)
status: open
opened: 2026-12-23
priority: P1
cost: H
parent: a-mould-draft-cannot-be-applied
---

DR6 of `docs/DRAFT-DESIGN.md`: from bounds on its surfaces' normals, that
a body is one-to-one along the pull direction. Not limited to planes, nor
to drafted bodies. A drafted box should certify at its own angle.

The kernel's question is built: `topo::releases_along`
(`crates/topo/src/release.rs`) answers proven, refuted with a line, or not
decided, by the arguments its module doc gives.

## Owed

- The bodies it does not decide
  (`a-body-releases-by-the-outline-of-its-shadows.md`).
- Where a document says it, among its checks and assertions (DESIGN
  `[assertions]`, `[open.lint-output]`, `crates/editor-core/CHECKS.md` DS8).
  The texts point two ways, so it is a fork.
- "At its own angle": that every face leans by an angle or more, which is
  a second question from releasing. What it means at a silhouette, where a
  round face's lean falls to zero, needs its own answer.
