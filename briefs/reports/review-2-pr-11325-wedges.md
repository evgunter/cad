# PR 11325, second reviewer: the material at the rim's paired edges tells a turned coin from a right one

Tried at eps 1e-6 as a reading, and as a rule at 1e-9, 1e-6 and 1.37e-12. On no branch: it ran behind a switch.

- **The reading exists**: `curved_overlap_sides` (`crates/topo/src/census.rs`) reads the two wedges at the meeting point
  and at each end of the run, on circles and other curves alike, by `wedge` and `strictly_inside` as `line_wedges` does.
- **Why it is silent today**: only the tier 3' census calls it, and there only where a record or a confirmed face pair
  answers for the run. An unrecorded run is refused as `UnrecordedContact`. `finish` and `validate_geometric` run tier 3,
  which reads no pair of edges so. The reviewer read this and did not run it with records.
- **Readings**: right, every pair disjoint; turned, every pair overlaps; none undecided. Bodies: keels at pi, 0, 1.0 and
  -2.0 (three faces) and at pi merged to two; coins of half-width 0.1, 0.3 and 0.6 of radius 0.5; a coin with both circles
  staggered; the coin with a section edge that passed tier 3 turned at c094458ded0.
- **By hand**: with the tool's angle w at the edge, the right wedges sum to 180 deg - w and the turned to 180 deg + w.
- **As a rule** (a region of two faces closes only where every such pair reads disjoint): the section body passes right
  with 7.349843, and is `SeamRegionCoverUnresolved` turned, at the three eps; two-faced keels likewise at 1e-9 and
  1.37e-12; four rows of the PR pass. Under 2 ms on a keel.
- **Place**: beside `rim_closes`, which has the pairs, for two faces only (from three on the count tells, and says
  `times: 2`). Ask the sides once per pair. An overlap, an undecided or unread pair: unresolved.
- **Not tried**: walls tangent to the torus at the rim (a wedge is a spike there); coins thinner than half-width 0.1
  (0.01 and 0.001 do not build); `Interval` and `Sym`; the fast sets.
- **STEP import** refuses the right and the turned bodies alike, for other reasons.
