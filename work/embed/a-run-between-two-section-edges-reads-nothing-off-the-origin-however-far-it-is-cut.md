---
id: a-run-between-two-section-edges-reads-nothing-off-the-origin-however-far-it-is-cut
kind: issue
title: A near run between two spline edges of many spans reads nothing away from the origin, however far it is cut
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-24
pr: 10420
branch: embed/a-splines-run-is-read-from-its-own-ends
---

**What it cost.** With an edge's rest asked (PR 10220) a donut cut by a rod
across its tube and a small rod with a hole drilled across it were refused, by
the cells' floor or their budget, where main embeds both. The rest's distance
to the trim, 10.94 eps, was never shown past the band.

**Why.** `Chord::curved` (`crates/geom-brep/src/extent/near_run.rs`) reads a
piece as its chord, run on to where the piece may reach along it unless its
rate along the chord is certified (`runs_along`). The rate is `Curve3::deriv`
over a stretch, which certifies on a spline only well under a knot spacing, and
a section edge has many. The piece was then run on to its cover's range along
the chord, two supports read from the world's origin: their rounding is the
distance out times the chord direction's width, which grows as the piece
shrinks. Pieces 7.6e-10 m long and 5.8e-8 m apart read zero.

**The mend.** The piece is held by how far its cover reaches from each of its
own two ends as well, and the lesser is taken.
`rows::an_edge_is_parted_from_its_own_curve_run_on_however_far_out` holds
splines of 60 and 400 spans: without it the first reads zero after 1,024 cuts a
unit out, and with it passes in 16.

**The same shape elsewhere** (searched: a cover's or a hull's support or range
along a direction, less a point's own, in `extent/`, `clearance.rs`,
`part_distance.rs` and `injective.rs`): `cover_range_from` (gone since), `window_of`'s
offsets, `support_gap`, `off_flat`, a frame's column in `injective`,
`Core::through` (`crates/geom/src/cover.rs`) and `window_near`
(`crates/geom-brep/src/curve_pair/span.rs`), the last two found by the review of PR 10420. None
takes its direction from a piece's own ends, so none grows as a piece shrinks.
Their rounding is about 1e-14 m a hundred metres out: nothing at eps 1e-9, a
hundredth of eps at 1e-12. The shape itself is
`how-far-a-region-runs-from-a-point-is-a-hand-written-subtraction`.
