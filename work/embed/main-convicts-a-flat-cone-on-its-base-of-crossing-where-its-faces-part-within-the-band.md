---
id: main-convicts-a-flat-cone-on-its-base-of-crossing-where-its-faces-part-within-the-band
kind: issue
title: main tells a valid flat cone on its base disc (R = 1, h = 25ε) that it crosses: distance reads cone and disc cells off the shared rim, where the faces are less than ε apart, as a coincidence
status: closed
opened: 2026-12-06
priority: P0
closed: 2026-12-15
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

**What was read, and what was not.** Read: the verdict, its witness
(the two stations and `d`), the receipt (one violation after about
15 000 splits), and that the cone and the disc share the rim. Not
traced: which cell pair the witness came from, or by which arm it was
offered. That the stations stand where the faces are under ε apart,
and that main reads such pairs by distance, is consistent with
`the-verifier-reads-a-separation-inside-the-band-as-a-coincidence-where-the-tiers-clause-says-ambiguous`;
it is not a trace.

**Head (`embed/wedge-clears`).** Between faces that share an edge
distance only clears, so those cells go to the angle reading (with no
strip: the strip is built for plane faces only); the body reads
`Refused(Budget { Pairs 65 536 }, cone × disc)` in both turns at both
scalars, never `Violated`. Pinned:
`self_intersection_proves_injectivity::a_flat_cone_on_its_base_is_never_told_it_crosses`.
The routing of that unit is what removes the conviction; this row
closes with it.

**Turned, refused by budget:** in four turns of the same cone at `500ε`,
and in the turns at 25ε that main does not convict, main and head alike
refuse `Budget { Pairs }` on cone × disc. Filed on its own:
`a-turned-flat-cone-on-its-base-is-refused-by-budget-where-as-built-it-holds`.

## Closed (2026-12-15, PR 8359)

Between two faces that share an edge, distance now only clears: a pair
it does not clear goes to the certificate, and a crossing there is
convicted only by a change of side (`[topology.tiers]`, "A pair of
cells shown to cross"). The flat cone on its base is no longer told it
crosses: it is refused at the pair budget (87 s on the merged head),
never `Crosses`. The turned cone's budget refusal stays open on its own
row, `a-turned-flat-cone-on-its-base-is-refused-by-budget-where-as-built-it-holds`.
