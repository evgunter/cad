---
id: near-concentric-spheres-cones-and-tori-are-signed-only-in-cells-as-narrow-as-their-axes-are-close
kind: issue
title: Near-concentric spheres, near-coaxial cones and tori about nearly one axis are signed off each other only in cells as narrow as they stand close, and a corner's second derivatives are still read off the box
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

Two near-coaxial cylinder walls are signed off each other in wide cells,
because `injective::about_cylinder` takes the wall's own radius out of the
rate before anything is enclosed. Three readings beside it still lose the
same term, and spend cells as narrow as the two faces stand close:

- **The other carriers.** Two near-concentric spheres, two near-coaxial
  cones, and tori about nearly one axis read `Psi::rate` and `Psi::second`
  off the image's box, where a radius square to the wall's own partial at
  every point is held apart from it.
- **A corner.** `injective::cornered` reads its three second derivatives off
  the box, two near-coaxial cylinders' among them.
- **A posed cylinder**, whose map is not the chart, reads the box.

No body met so far asks for one of these: it is recorded so that the next
refusal of the kind `Budget { Pairs }` between two such faces is known.

## Fix

The cylinder's, per carrier: write `ψ∘Φ`'s partials with the wall's own
offset taken out, each remaining term one harmonic read by
`Surface::jet_along`, and meet the result with the box's.
