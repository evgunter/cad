---
id: main-red-a-half-round-boss-with-a-drilled-wall-refuses-its-cut-at-the-least-eps
kind: issue
title: main red (slow set, least ε): a half-round boss with a drilled wall refuses its cut on a ring's winding
status: open
opened: 2026-12-26
---

`blend_partial_revolve_rims::a_half_round_boss_with_a_drilled_wall_blends`
(`crates/sweep/tests/blend_partial_revolve_rims.rs:417`, slow set) fails on
main at `2fbbdaef7aa` with `CAD_TOLERANCE_EPS=1.37e-12`, the least ε. The
drilled boss is a subtract, and it refuses:

> Escalated { decision: SelfCheck(RingWinding), .. margin:
> [5.34e-14, 9.37e-9] .. predicate: "geom_brep::MeetRead::Stretch" }

It passes at 1e-9 and 1e-6. Not looked at: the merge that brought it in, and
why the stretch is read so wide.

Found by the NEWVERBS lane `newverbs/profile-regions` (PR 10225), which fails
with the same text.
