---
id: a-cusp-tangent-to-the-other-solids-walls-refuses-as-a-broken-invariant
kind: issue
title: A prism whose cusp leaves along the other solid's tangent wall refuses every operation as a broken invariant, since every sheet beside the bound abstains
status: open
opened: 2026-12-24
---

`crates/topo/src/boolean/recl.rs`, the flanker's membership, refuses
`ClassificationInvariant` ("every sheet of a line cone abstains on a
flanker's bound") where a wall of one solid leaves the common edge tangent
to every face the other solid has there. A sheet abstains
(`sectors::Departed::Abstains`) where the touch it is read across does not
decide the bound, and its comment leaves the bound to "the cells beside".
Where all of them abstain there is no such cell. That is a limit of the
reading and no broken invariant, and it is told as one.

**The poses.** Two prisms with a common vertical edge, the second's corner a
cusp's outside, both its edges along one tangent, which is also the
tangent of one of the first's walls. Edges as heading, curvature (left
positive) and length:

- the first `[(180°, −0.7, 0.61), (270°, 0, 0.5063)]` over `z ∈ [0, 1]`, the
  second `[(90°, 1, 0.47), (90°, 0.7, 0.39)]` over `z ∈ [0, 0.5]`: all six
  operations;
- the first `[(90°, −0.7, 0.61), (225°, 0.7, 0.5063)]`, the second
  `[(45°, 1.6, 0.47), (45°, 0, 0.39)]`, both over `z ∈ [0, 1]`: all six;
- the first `[(90°, 1, 0.61), (45°, 1.6, 0.5063)]` over `z ∈ [0, 1]`, the second
  `[(225°, 1, 0.47), (225°, 0.7, 0.39)]` over `z ∈ [−0.5, 1.5]`: three of the
  six.

In each the walls bend apart, so where the wall stands against each of the
two is decided at second order. Until a cusp's corner was read these
refused before they got here, as the corner's own coincidence.

**What done is.** The three poses build, or refuse in words that say that the
wall's side was not read.
