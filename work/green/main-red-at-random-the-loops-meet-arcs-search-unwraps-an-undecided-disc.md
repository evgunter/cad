---
id: main-red-at-random-the-loops-meet-arcs-search-unwraps-an-undecided-disc
kind: issue
title: Main red at random (slow set, least eps): the loops-meet-arcs search panics in its fixture where the strut to a disc is undecided over the box
status: open
opened: 2026-12-29
priority: P2
cost: E
---

`topo`'s `validate::loops_meet_arc_rows::a_box_answers_an_outline_and_a_hole_with_arcs_as_every_member_does`
(slow set) draws a new seed on each run. At the least ε
`CAD_FUZZ_SEED=0x7ce3370a9a6942b3 CAD_FUZZ_EFFORT=1` panics:
`plant_disc_face` (`crates/topo/src/test_support_fixtures.rs`) unwraps
the strut that it runs to the disc's rim (`mev_line`):
`DescriptionUncertified { .. ParamSpan .. }`, the span's margin
`[6.8e-13, 2.7e-10]` against a band of `1.37e-12`
(`geom_brep::IntervalSpan::Forward`).

- **Seen** in the 12-28 nightly (run 52231440220, main `2d867c8eb8`), and
  again with that seed on main `be0ce7d8013` (run 52476120014).
- **It is the fixture, by reading.** In `build`, the arms for a lone vertex
  and for a loop of pieces answer `None` where a step refuses, and the search
  counts the draw as "not built". The arm for a disc calls
  `plant_disc_face`, which returns no refusal and unwraps. So the search never
  reached its question on this draw, and nothing here says that the kernel is
  wrong.

**Done when** a disc whose strut is undecided over the box is "not built" too,
and the seed passes at the least ε.
