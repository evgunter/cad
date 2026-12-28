---
id: a-meets-ball-at-interval-holds-both-centres-where-two-radii-are-equal
kind: issue
title: At Interval a meet's ball holds both parts' centres where their radii cannot be ordered, fixed only at the census's common_reach
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P2
cost: E
refs: [8476]
---


Found by the meet build of PR 8476 (`heldrecords/held-tangency`,
2026-12-06), confirmed in its delta review.

**The defect.** `crates/geom/src/cover.rs` `smaller` (about line 633),
read by `Node::ball_and_box` for a meet (about line 1477), picks a
ball by `(a.1 − b.1).select_le_zero(...)`. At `Interval`, where the two
radii are equal, the sign does not decide, and the pick holds both
balls' centres per coordinate. A carrier reading levered from that
centre reads a swing the pair does not have. Demonstrated on
`revolves_on_one_axis`: the census's coaxial bore/wall pair read over
the meet's own ball escalated on `tangent_locus_internal_gap_floor`
(enclosure [0, 0.25]) where `f64` decided, red on
`m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval`.

**Fixed only at one reader.** `boolean::common_reach` stopped reading
the meet's own ball (PR 8476). `crates/topo/src/cover.rs` `meet_within`
(about line 245) and every other reader of a meet's `Cover::ball`
(e.g. `crates/topo/src/census/depth_gap.rs`, about line 693) keep it.

**Owed.** The pick fixed in `geom::cover` (a ball both candidates'
centres do not widen: the narrower box's ball, or a hull of the two
balls when the radii do not order), and `common_reach` back on the
meet's own ball (`two-constructions-of-where-two-faces-covers-meet.md`).

## Closed (2026-12-24, tracker clean-up): merged into `two-constructions-of-where-two-faces-covers-meet`

The defect is what the second construction exists to avoid, and both are fixed by one change to the meet's ball in `geom::cover`.
