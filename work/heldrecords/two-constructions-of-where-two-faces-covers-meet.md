---
id: two-constructions-of-where-two-faces-covers-meet
kind: issue
title: Two constructions of where two faces' covers meet: meet_within and the census's common_reach, the latter wider than its box
status: open
opened: 2026-12-07
priority: P2
cost: E
refs: [8476]
---


Found in the delta review of PR 8476 (`heldrecords/held-tangency`,
2026-12-07).

**Two constructions.** `crates/topo/src/cover.rs` `meet_within` (about
line 236) calls itself "the one construction of where two regions
meet": the meet's own ball (`geom::cover::Cover::ball`, the narrower of
its parts' balls narrowed by its box), widened by a tolerance. The
census's face–face touch reads another: `boolean::common_reach`
(`crates/topo/src/boolean/mod.rs`, about line 8823), a ball about the
meet box's centre out to the nearer face's far point
(`ExtentBall::of_cover_from`), taken there because of the Interval
defect in `a-meets-ball-at-interval-holds-both-centres-where-two-radii-are-equal.md`.

**`common_reach` is wider than it need be (m1).** Its radius is
`min(far_a, far_b)` about the box centre; the box's own half-diagonal
is never applied, though every shared point lies in the box. The
reviewer measured it wider than either face's ball: two squares meeting
only at a corner, √2 against 0.707; collinear segments [0, 10] and
[5, 100], 7.5 against 5. A wider ball only refuses more (a longer lever
reads a tilt definite sooner), so no verdict it grants is wrong, but
`min(far_a, far_b, the meet box's half-diagonal)` is sound and
narrower. `ExtentBall::of_box` is a pinned lever door
(`scripts/gates/lever-doors.sh`), so the narrowing belongs in the
cover's own arm, not at the reader.

**Owed.** One construction of the meet's ball, read by both, narrowed
by its box, with the Interval defect fixed where the ball is built;
re-run `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval`
and `union_fold_face_face_touch` at both ε.
