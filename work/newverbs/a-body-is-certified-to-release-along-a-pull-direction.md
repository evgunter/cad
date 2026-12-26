---
id: a-body-is-certified-to-release-along-a-pull-direction
kind: unit
title: A checker certifies that a body releases from a mould along a pull direction (DRAFT-DESIGN DR6)
status: dispatched
opened: 2026-12-23
priority: P1
cost: H
parent: a-mould-draft-cannot-be-applied
---

DR6 of `docs/DRAFT-DESIGN.md`: from bounds on its surfaces' normals, that
a body is one-to-one along the pull direction. Not limited to planes, nor
to drafted bodies. A drafted box should certify at its own angle.

What the checker returns, and where it sits among the document's checks
and assertions, is to be read off DESIGN `[assertions]` and `[open.lint-output]`
before it is built. If that leaves several good answers, it is a fork.

Not dispatched with the first lanes: they already queue for the one build
slot of the box.
