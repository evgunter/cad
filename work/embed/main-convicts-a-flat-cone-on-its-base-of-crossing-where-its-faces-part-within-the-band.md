---
id: main-convicts-a-flat-cone-on-its-base-of-crossing-where-its-faces-part-within-the-band
kind: issue
title: main tells a valid flat cone on its base disc (R = 1, h = 25ε) that it crosses: distance reads cone and disc cells off the shared rim, where the faces are less than ε apart, as a coincidence
status: open
opened: 2026-12-06
priority: P1
---


## Finding (embed/wedge-clears, 2026-12-06)

The body: the triangle `(0,0) (1,0) (0, 25ε)` revolved a full turn
(`sweep::revolve`, full revolution about the sketch `y` axis), the
sketch plane turned about `(1, 2, 3)` by `0.9` and about `(3, −1, 2)`
by `−1.3`; ε = 1e-9. A valid body: tier 3 passes it, and as built
(unturned) it holds at its root. Its cone and its disc share the rim
circle and part at about `2.5e-8` rad all the way round, so within
about `R/25 = 4 cm` of the rim they are less than ε apart.

**Main (`2c29c86cc`), sweep's `injective` helper, budget 65 536:**
`Violated` at both scalars in both turns, cone (`2v1`) against disc
(`3v1`), about 15 000 splits. Turn `(1,2,3)·0.9`, f64: stations
`(-0.10215581, -0.50052438, 0.82527331)` on the cone and
`(-0.10215581, -0.50052438, 0.82527331)` on the disc, `d = 7.35e-10`;
the stations stand about 3 cm in from the rim (radius 0.97), where
the faces are `0.03 · 25ε = 0.75ε` apart. Turn `(3,−1,2)·−1.3`: the
same `d` at radius 0.97.

**Which arm** (read from the code path and the witness, not traced cell
by cell). The pair's two cells are not near the rim: their balls
are clear of it, so `Near::of` is empty and `Bound::pair` (in
`crates/topo/src/clearance.rs`) read them by distance; the separation
of their boxes is undecided, and the exhibit arm offered the pair to
the verifier at a subtree root, which decided the stations' separation
`Zero` at `SELF_INTERSECTION_GAP` and confirmed it: a separation of two
faces that meet, inside ε of each other beside the rim, read as a
coincidence. It is the defect of
`the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous`
on curved faces.

**Head (`embed/wedge-clears`).** Between faces that share an edge
distance only clears, so those cells go to the angle reading (with no
strip: the strip is built for plane faces only); the body reads
`Refused(Budget { Pairs 65 536 }, cone × disc)` in both turns at both
scalars, never `Violated`. Pinned:
`self_intersection_proves_injectivity::a_flat_cone_on_its_base_is_never_told_it_crosses`.
The routing of that unit is what removes the conviction; this row
closes with it.

**Not this routing:** in four turns of the same cone at `500ε`, main and
head alike refuse `Budget { Pairs }` on cone × disc (so do the
turns at 25ε that main does not convict). Main has no routing, so the
routing is not why; the cause is not traced.
