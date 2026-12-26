---
id: a-mould-draft-cannot-be-applied
kind: issue
title: no draft: a part's walls cannot be tilted for a mould
status: closed
opened: 2026-12-23
priority: P0
cost: H
closed: 2026-12-24
---

Draft tilts selected walls a small angle away from a pull direction, so a
moulded or cast part releases. The design is ratified
(`docs/DRAFT-DESIGN.md`, DR1–DR6), and its status line says no unit has
been cut. No verb, node or tool exists.

## The unit

DR1's first scope: plane walls only, pivoted about their trace on the
neutral plane, with a typed refusal naming the wall kind for the rest
(DR2: a certified re-geometry pass that changes no topology). Then the
document node, the Python door and the viewer tool. A cylinder wall
becomes a cone; the design makes it a later unit, to be filed when this
one lands.

## Done when

A box, and a box with a pocket, draft at 2° from a chosen neutral plane,
match their closed-form volumes, and can be filleted afterwards.

## Closed

By its three units: `the-kernel-tilts-plane-walls-about-a-neutral-plane`,
`a-document-and-python-draft-a-parts-walls` and
`the-viewer-has-a-draft-tool`. What DR1 to DR6 ask for beyond them is the
table at the top of `docs/DRAFT-DESIGN.md`.
