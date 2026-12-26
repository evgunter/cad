---
id: the-clevis-has-a-pin-bore-and-no-pin
kind: issue
title: The clevis has a bore through both ears and no pin, which is where a person would claim that a pin clears its bore
status: parked
opened: 2026-12-26
priority: P3
cost: E
blocked_on: [11496]
---


`demos/tour/src/clevis.rs` bores a pin hole through both ears and both hubs.
A clevis is a joint, and whether its pin fits is the first thing that a person
would ask of it. The tour asks that question of a chain link made for it
(`demos/tour/src/chain.rs`, `joint`), because `clevis.rs` was held by PR 11496
at the time.

Give the clevis its pin, through both ears, and claim its play there. Then see
whether `chain::joint` still earns its place: it also claims the play over the
shop's tolerances, and the clevis has none yet.

Parked on PR 11496, which edits `clevis.rs`.
