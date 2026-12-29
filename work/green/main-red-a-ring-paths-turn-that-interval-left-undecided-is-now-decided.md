---
id: main-red-a-ring-paths-turn-that-interval-left-undecided-is-now-decided
kind: issue
title: Main red (slow set): two topo rows that pin a split escalating at Interval on the ring path's turn now see it build
status: open
opened: 2026-12-29
priority: P2
cost: S
---

Two slow rows of `topo` are red on main at `b472db9be35` (2026-12-29, ε 1e-9,
run by name), each because a split at `Interval` that it pins as escalating on
the ring path's turn (`RingPathRead::Turn`) now answers:

- `a_band_cut_at_its_hole_alone::an_undecided_side_of_a_divided_ring_escalates_at_interval`
  (`crates/topo/tests/a_band_cut_at_its_hole_alone.rs:135`): `normal +1: the side
  is undecided, and one was picked`. The pocket at `+x`, whose section's far
  point stands half a turn from the rim's vertex.
- `splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form`
  (`crates/topo/src/splitting/lens_rest_rows.rs:225`): `no pose splits at
  Interval: [AsBuilt, FarOut]`. The bodies built hold what the row asks of
  the ones at f64.

**The pins are stale since PR 12090** (`ca3d8ac1ac5`, carrying PR 11398): it
reads a further arrival point where the chord's middle is half a turn off, so
the turn is decided, and rightly. The SECTARMS orchestrator traced it on
2026-12-29: both references agree there, and the halves are right in 577 drum
and 80 sliver cases at `Interval`. What is left is to pin the two rows to the
answer, and to bring up
`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`.
