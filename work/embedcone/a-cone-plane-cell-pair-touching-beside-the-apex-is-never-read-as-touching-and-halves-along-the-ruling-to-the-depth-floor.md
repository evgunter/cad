---
id: a-cone-plane-cell-pair-touching-beside-the-apex-is-never-read-as-touching-and-halves-along-the-ruling-to-the-depth-floor
kind: issue
title: A cone/plane cell pair whose enclosures touch beside the apex holds no Near piece, so the distance fall-through halves it by metres along v to the depth floor
status: closed
opened: 2026-12-10
closed: 2026-12-24
priority: P2
cost: M
---


## Finding

Filed by lane `embedcone/rate-axis` (2026-12-10, PR 8907). With a
rate-named axis (a candidate, not merged: branch
`embedcone/rate-axis-fix4` and the lead row
`a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps`),
the thousandth sliver
(`a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose`,
`crates/sweep/tests/self_intersection_proves_injectivity.rs`) refuses
`Budget(Depth)` as built, moved out and in the non-dyadic pose. A trace
(run 48576394791, branch `embedcone/rate-axis-depth-trace`, a print at
the distance fall-through's split refusal in `clearance.rs`'s walk, the
`split_by(pair, x, y, axes, None)` call) reads every refusing pair alike:

- the cone cell (face `1v3`) `u ∈ (2.4053, 2.4544)`, still `0.049` wide
  across its ruling, `v` about `0.0045`–`0.0087` off the apex, about
  `3·10⁻⁴` long;
- the plane cell (face `7v3`) `u ∈ (0, 2.5·10⁻⁴)`, `v` at the cone
  cell's depth, beside the apex;
- their enclosures' separation `[0 to 10⁻¹³, 7·10⁻⁴ to 10⁻³]`: they
  touch;
- the support test read and not parting (`along = Some(false)`), and no
  `Near` piece, so the touching arm never runs: the pair goes to the
  distance fall-through, which halves by metres (`Axes::Metric`). Near
  the apex the cone cell's width across `u` in metres (`0.049·|v|`) is
  no more than its length along `v`, so `v` is halved to depth 40.

The two faces share the ruling and meet at the apex, so a pair that
touches there is a touching pair the walk does not see as one. Before
the rate's axis the walk refused first at the ruling's departure
(`Uncertified` at the shared edge) and never reached this pair.

## What is needed

The pair read as touching (a `Near` piece at the apex or the ruling's
end) or decided otherwise, so the three poses leave `Budget(Depth)`;
re-pin the thousandth sliver when they do. On main the sliver refuses
first at the ruling's departure and never reaches this pair, so the
row matters once a rate-named axis (or anything else) signs the cells
beside the ruling. The fall-through, `Near`
and `split_by` are EMBEDWALK's walk ground (`clearance.rs`): the change
lands there, or is coordinated with it.

## The thousandth sliver now holds (2026-12-10, EMBEDWALK, PR 8769)

`a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose`
(renamed from `…_refuses_beside_its_ruling_at_the_walks_depth`,
`crates/sweep/tests/self_intersection_proves_injectivity.rs`) reads
`Embedded` in every pose at f64, both cones; the `Interval` leg still
refuses at the apex window. Hosted `probe.yml`, default ε, slow set:
PR 8907's head `4acbc9cda9` (without PR 8643) refuses as the old pin
read (run 48653688362); main `df0e599bd9` (8643, before 8907) already
reads `Embedded` in its four poses (run 48653666001), and so do main
before PR 8910 (run 48652100983) and main `65bc9018c8` (run
48649168899). So the move is 8643's cover reading of a cell's support
(`clearance` `Hull::Chart`), not 8910's `clip_to_cell`: 8907 was gated
without 8643. The pin is re-pinned at `Embedded` by PR 8769, with
EMBEDCONE's OK.

## Closed (2026-12-24, tracker clean-up): fixed

The witness left `Budget(Depth)` and is re-pinned, which is what the row asked for:
`a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose` asserts `Embedded` in every
pose at `f64`, since a cell's support is read off its carrier's cover (`Hull::Chart`, PR
8643). The `Interval` leg refuses in the split, which is
`an-interval-cut-through-a-cones-apex-refuses-its-sector-window`.
