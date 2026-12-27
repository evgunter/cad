---
id: boxes-along-a-steps-sides-are-too-narrow-for-intervals-at-the-least-epsilon
kind: issue
title: On intervals at the least epsilon a step round an outline with an arc is left undecided, as is a square boss off by 1.2 of epsilon
status: open
opened: 2026-12-27
priority: P3
cost: M
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` parts a step whose outline is not convex by boxes
along its sides (`crates/topo/src/release.rs`, "By its sides"). On
intervals at ε = 1.37e-12 three parts that release are `NotDecided`, each a
step on both sides of a plate:

- an L with rounded corners, and a square with a bay of half a disc. Each
  loop of an outline has to close to within an eighth of how far its boxes
  reach out (`Outline::closes`, `crates/topo/src/shadow.rs`), which is about
  1.4e-15 for the L. The ends of an arc are enclosed by about as much;
- a square boss pulled askew by 1.2 of ε, where little of ε is left for the
  boxes.

The answer is safe. The cause is how wide the sides are enclosed: with each
enclosure replaced by its middle, all three are proven. On `f64` they are
proven at that ε, and on intervals from ε = 1e-9 up. The rows of
`crates/sweep/tests/a_body_releases_along_a_pull.rs` that are left out at
that ε are at `turns_are_sharp` in `hollow_steps` and
`nearly_upright_walls`.

## Owed

The ends of an arc read off the vertices that it shares with the sides next
to it, so that a loop closes by construction, and not by two enclosures of
one point.
