---
id: main-red-a-thin-slab-fixture-is-one-tolerance-thick-at-1e-6
kind: issue
title: Main red: a boxed query's slab fixture is 1e-6 thick and does not build at a tolerance of 1e-6
status: closed
opened: 2026-12-24
closed: 2026-12-24
---


`solid_contain::boxed_query_rows::a_boxed_query_of_a_thin_slab_answers_as_its_points` (`crates/topo/src/solid_contain.rs`) builds a prism of height `1e-6` at the run's tolerance. The kernel job's pass at `ε = 1e-6` panics in the fixture (`crates/topo/src/test_support_fixtures.rs:779`): `DescriptionUncertified { error: IntervalNotForward { verdict: Zero(..) } }`, the side edge's length reading zero in a band whose zero is `1e-6`. It passes at the witness tolerance.

It is deterministic at that tolerance and came with the test, in `fed321ad396` (2026-12-24). Seen on PR 10678, run 51614752999, whose branch touches neither file; every other kernel test passed there at all three tolerances.

Fix: state the slab's thickness as a multiple of the band, as its neighbours in the module could too.

## The same commit's fuzz row is over the time bar

`geom-brep curve_face::line_patch::rows::a_boxs_crossings_are_every_members`, also added by `fed321ad396`, costs 6.5 s alone in the fast set (bar 1.0 s), in the same run's kernel job. It belongs in the slow set.

Closed: the slab is 100 ε thick where that is more than `1e-6`, and the fuzz row is on the slow list of `.config/nextest.toml`.
