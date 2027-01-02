---
id: a-chart-constant-across-a-plane-loses-its-refusals-name-in-the-planes-frame
kind: issue
title: A plane's readings but its slope across a wall's side are the world's: in the plane's frame a chart constant across the locus is no longer refused by name
status: open
opened: 2026-12-29
priority: P2
cost: M
---

A spline wall is read against a cylinder, cone, sphere or torus in a frame that
turns with the pair (`crates/geom-brep/src/ssi/enclose.rs`, `Seat`). Against a
plane one reading is: the wall's slope across the plane, which the boundary pass
takes over a strip beside a side (`crates/geom-brep/src/ssi/boundary.rs`,
`Partner::partial`). Every other reading against a plane, the search's and the
tube's, is on the world's axes (`crates/geom-brep/src/ssi/residual.rs`,
`turns_with`), so how wide it is depends on how the pair is turned.

## Seen

With `turns_with` answering for a plane too, `geom-brep` at ε 1e-9 is 4,922 of
4,923. The red row is `ssi/certify.rs`,
`a_chart_constant_across_the_locus_refuses_on_a_net_that_is_not_one_point`: a
wall whose net has two equal columns, so that `S_v` is exactly zero, against a
plane. `probe_tube_chart` has to refuse `WallConstantAcrossLocus`. In the
plane's frame it answers a rung whose clearance is undecided, from −∞ to ∞.

Read, and not traced: equal points give an exact zero in the world's axes, and
turned into another frame each is a box a rounding wide, whose difference is a
box about zero. The refusal's test is an exact zero
(`crates/geom-brep/src/ssi/enclose.rs`, at `WallConstantAcrossLocus`).

**Do not widen it before that is traced.** An undecided rung is not a clearance,
but which refusal the ladder ends in, and that it ends in one, was not looked at.

## Not known

- Whether a wall like that against a curved partner, which is seated today,
  loses the name already. The rows ask it of a plane alone.
- Any pose that needs the other readings turned. None is known: with the slope
  alone the poses of
  `work/sectarms/a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart.md`
  answer alike as drawn and turned, which is why this is P2.

## Done when

Every reading of a wall against a plane is as wide however the pair is turned,
and that net is still refused by its name.
