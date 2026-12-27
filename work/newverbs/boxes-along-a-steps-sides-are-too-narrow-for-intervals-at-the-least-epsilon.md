---
id: boxes-along-a-steps-sides-are-too-narrow-for-intervals-at-the-least-epsilon
kind: issue
title: On intervals at the least epsilon a step round an outline with an arc or many sides is left undecided
status: open
opened: 2026-12-27
priority: P3
cost: M
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` parts a step whose outline is not convex by boxes
along its sides (`crates/topo/src/release.rs`, "By its sides"). On
intervals at ε = 1.37e-12 six parts that release are `NotDecided`. Five are
a step on both sides of a plate, and one a post over a hole of its shape:

- an L with rounded corners, and a square with a bay of half a disc. Each
  loop of an outline has to close to within an eighth of how far its boxes
  reach out (`Outline::closes`, `crates/topo/src/shadow.rs`), which is about
  1.4e-15 for the L. The ends of an arc are enclosed by about as much;
- a comb and a spiral, whose share of ε is spread over some twenty sides or
  more, so that their boxes reach out by 1.1e-14 at the most. The spiral cut
  in both sides is proven one way and undecided the other;
- a square boss pulled askew by 1.2 of ε, and an L that is off its hole by
  0.6 of ε, where little of ε is left for the boxes.

The answer is safe. The cause is how wide places are enclosed. On `f64` the
same reading proves all six at that ε, and on intervals it does from
ε = 1e-9 up. With the enclosures of the sides replaced by their middles the
rounded L, the bay and the boss were proven on intervals too, and the comb
was not: its boxes are only some hundred roundings of a coordinate wide.
At that ε the rows of `crates/sweep/tests/a_body_releases_along_a_pull.rs`
ask only that the six are not refuted (`never_refuted`).

## Owed

The ends of an arc read off the vertices that it shares with the sides next
to it, so that a loop closes by construction, and not by two enclosures of
one point.
