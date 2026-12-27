---
id: two-segments-a-hair-inside-the-bands-edge-are-refused-an-overlap-that-is-no-run
kind: issue
title: Two segments whose overlap is a hair either side of the band's edge refuse at Interval, and the fuzz row that compares it with their meeting fails
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`topo`'s `census::segment_fuzz::two_segments_overlap_exactly_where_their_meeting_is_a_run` fails under
`CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x7192ca086ca456ba CAD_FUZZ_EFFORT=1`: at ε 1e-12, over 9.9889e-12, the
overlap is refused (`geom_brep::EdgePairPose::Overlap`, on `[9.99978e-12, 1.00000095e-11]`, the band's edge at 1e-11
inside it) and the meeting reads no run. The enclosure is a relative 2e-5 wide and straddles the edge, so the
two questions, rounded apart, need not agree there. Run on two trees at main of 2026-12-27, one of
them with PR 11851 alone: the same.

Likely the row's to allow for: a refusal whose margin holds the band's edge is no disagreement. Done
when the row says so, or the overlap's margin is as tight as the meeting's.
