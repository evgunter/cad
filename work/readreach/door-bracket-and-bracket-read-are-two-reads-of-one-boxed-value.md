---
id: door-bracket-and-bracket-read-are-two-reads-of-one-boxed-value
kind: issue
title: CertifiedEnclosure::door_bracket and PR 9104's bracket_read are two bracket reads of one boxed value, where E12 has any bracket taken of the value go through the one door
status: closed
opened: 2026-12-20
priority: P2
cost: E
refs: [9639, 9104, tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it]
closed: 2026-12-23
---


Filed by EMBED's pair-chart fix pass (PR 9639), at the orchestrator's
direction.

PR 9639 adds `CertifiedEnclosure::door_bracket`
(`crates/geom-core/src/real.rs`, with `const DOOR`): at `Sym`, a moving
value's certified bracket met with its expression's first-order
enclosure through `sym::read::bracket`. It is `None` where the door is
shut or a bracket was moved, and at every other scalar. PR 9104
(`boxfinish/two-doors`) adds `CertifiedEnclosure::bracket_read`, the
certifying lanes' bracket read, which at `Sym` is "its numeric
channel's own enclosure (owed to
`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`)".

E12 (`docs/ERROR-DESIGN.md`, as Ev reworded it on PR 8421) has a value
that moves read through its expression at one door, "any bracket taken
of the value" included. Once both land there are two bracket reads of
one boxed value: `bracket_read` at `Sym` should be the door's
(`door_bracket`'s reading), and the two should become one read.

## Closed (2026-12-23): one read (`readreach/one-view-of-ends`)

`door_bracket` and its `DOOR` constant are deleted. `bracket_read` at
`Sym` is `Interval::from_certified` of the value, which reads its ends,
and those are the door's where the value moves. That a lane gets a
bracket and not the pair is the interim owed to
`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`,
marked at the definition. `clearance::pair_chart` was `door_bracket`'s
one production reader: it reads `ends`, at a scalar whose arithmetic
encloses.
