---
id: boxes-along-a-steps-sides-are-too-narrow-for-intervals-at-the-least-epsilon
kind: issue
title: On intervals at the least epsilon a step round an outline with an arc, or off by most of epsilon, is left undecided
status: open
opened: 2026-12-27
priority: P3
cost: M
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` parts a step whose outline is not convex by boxes
along its sides (`crates/topo/src/release.rs`, "By its sides"). On
intervals at ε = 1.37e-12 three parts that release are `NotDecided`:

- an L with rounded corners, on both sides of a plate or over a hole of its
  shape. Each loop of an outline has to close to within an eighth of how far
  its boxes reach out (`Region::gap`, `crates/topo/src/shadow.rs`), which is
  about 1.4e-15 for the L. The ends of an arc are enclosed by about as much;
- a square boss pulled askew by 1.2 of ε, and a sharp L that is off its hole
  by 0.6 of ε, where little of ε is left for the boxes.

The answer is safe. The cause is how wide places are enclosed. On `f64` the
same reading proves all three at that ε, and on intervals it does from
ε = 1e-9 up. At that ε the rows of
`crates/sweep/tests/a_body_releases_along_a_pull.rs` ask only that the three
are not refuted (`never_refuted`).

## Owed

The ends of an arc read off the vertices that it shares with the sides next
to it, so that a loop closes by construction, and not by two enclosures of
one point.
