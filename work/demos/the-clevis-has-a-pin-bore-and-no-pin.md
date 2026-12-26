---
id: the-clevis-has-a-pin-bore-and-no-pin
kind: issue
title: The clevis has a bore through both ears and no pin, which is where a person would claim that a pin clears its bore
status: closed
opened: 2026-12-26
priority: P3
cost: E
closed: 2026-12-26
branch: demos/small-scenes
---


`demos/tour/src/clevis.rs` bores a pin hole through both ears and both hubs.
A clevis is a joint, and whether its pin fits is the first thing that a person
would ask of it. The tour asks that question of a chain link made for it
(`demos/tour/src/chain.rs`, `joint`).

Give the clevis its pin, through both ears, and claim its play there. Then see
whether `chain::joint` still earns its place: it also claims the play over the
shop's tolerances, and the clevis has none yet.

## Closed

The clevis has a round pin through both ears, proud of both hubs, and its document claims `Node::clearance(pin, part, at least play)` between the two whole bodies, so one claim covers both ears. The stop asks it at both heights of the foot, and holds the pin to its volume and its four vertices. The gap is held from below by the claim (all but a ten-thousandth of it holds), and otherwise by the two radii.

**A claim a little past the gap refuses** where it should be violated, and so does the claim over a pin too fat for its bore: `work/clear/a-claim-a-little-past-the-gap-between-two-bodies-as-drawn-refuses-by-budget.md`. The test shows a violation, told apart from a refusal, by a claim of sixteen gaps.

**`chain::joint` still earns its place.** It asks its play over every pair of radii within a shop's tolerances, and the clevis asks only of the sizes as drawn. Its test holds the gap from both sides, which the clevis cannot until the row above closes.
