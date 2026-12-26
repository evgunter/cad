---
id: two-constructions-of-where-two-faces-covers-meet
kind: issue
title: Two constructions of where two faces' covers meet: meet_within reads the meet's own ball, whose pick holds both centres at Interval, and the tangency touch reads a box-centred ball to avoid it
status: open
opened: 2026-12-07
priority: P2
cost: E
refs: [8476]
---


Found in the delta review of PR 8476 (`heldrecords/held-tangency`, 2026-12-07). Names re-read and trimmed 2026-12-24.

**Two constructions.** `crates/topo/src/cover.rs` `meet_within` calls itself "the one construction of where two regions meet": the meet's own ball (`geom::cover::Cover::ball`, the narrower of its parts' balls), widened by a tolerance. The Boolean's tangency touch reads another, `boolean::meet_ball` (`crates/topo/src/boolean/mod.rs`, through `ExtentBall::of_cover_boxed`): a ball about the meet box's centre. It was `common_reach`, which was wider than its box; `meet_ball` is capped by the box's corner, so that half is done.

## Merged from a-meets-ball-at-interval-holds-both-centres-where-two-radii-are-equal (2026-12-24)

**The defect the second one avoids.** `crates/geom/src/cover.rs` `smaller`, read for a meet's ball, picks a ball by the sign of the difference of two radii. At `Interval`, where the radii are equal, the sign does not decide and the pick holds both balls' centres per coordinate. A carrier reading levered from that centre reads a swing the pair does not have. Demonstrated on `revolves_on_one_axis`: the census's coaxial bore/wall pair, read over the meet's own ball, escalated on `tangent_locus_internal_gap_floor` (enclosure [0, 0.25]) where `f64` decided. Every other reader of a meet's `Cover::ball` keeps the defect, `meet_within` and `census/depth_gap.rs` among them.

**Owed.** The pick fixed in `geom::cover` (the narrower box's ball, or a hull of the two balls where the radii do not order), then one construction of the meet's ball, narrowed by its box, read by both. `ExtentBall::of_box` is a pinned lever door (`scripts/gates/lever-doors.sh`), so the narrowing belongs in the cover's own arm. Re-run `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` and `union_fold_face_face_touch` at both ε.
