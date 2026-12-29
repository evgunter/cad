---
id: main-red-a-ring-paths-turn-that-interval-left-undecided-is-now-decided
kind: issue
title: Main red (slow set): two topo rows that pin a split escalating at Interval on the ring path's turn now see it build
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: M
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

Settle first which it is: a turn that is now read and rightly decided, whose
rows and
`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md` are
then to be brought up, or a side picked where the box leaves it open, which
would be a wrong body.
Not bisected. The second row was blessed for the refusal on 2026-12-26
(`work/green/main-red-the-sliver-as-built-refuses-its-split-at-interval.md`). Seen
while checking PR 11663's run against main, which reads the same.

## Closed (2026-12-29): read and rightly decided, the rows brought up

Traced for SECTARMS. PR 12090 (`ca3d8ac1ac5`) turned both. Where the chord's middle leaves the turn
open, `loop_holds_outer` goes on to arrive at the loop's edges in turn
(`IslandReading::of_each_edge`), and at the next arrival both references
agree: turns 0.20135792 and 2.94023473, enclosed to about 1e-14, against
asin 0.2 worked to 40 digits. Over 577 pocketed drums and 80 slivers at
`Interval`, every split that builds has the halves `f64` gives.

- The drum's row is now `a_divided_rings_side_is_read_at_interval`: both
  pockets, the plane facing either way, each half at rest and at its volume.
- `lens_fixture::sliver` takes no refusal. The slivers as built and a hundred
  units out build at `Interval`, and the turned and mirrored ones do where
  their section's width is inside ε.
- That an open turn is not picked is held by `ring_path`'s own
  `a_half_turn_over_a_box_that_holds_both_ways_round_escalates`.
