---
id: a-shallow-saddle-by-a-plane-certifies-upright-and-refuses-turned
kind: issue
title: A shallow saddle cut by a plane certifies upright and refuses turned
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by PR 9826's reviewer, and reproduced by the
`sectarms/spline-node-at-rest-osculating` lane. It is there without that
PR's change.

## What

The wall `z = 0.005x² − 0.005y²` over `[−0.1, 0.1]²` against `z = 0`, at
ε 1e-9. Upright it is read with its node and carried. With the pair turned
by 0.7 about `(1, 2, 3)` the classification refuses
`Pinched { predicate: "spline_critical_unread" }`. The reviewer saw the
refusal in 10 of 30 generic turns. The steep saddle
(`z = x² − y²`) reads alike turned
(`pair_section::spline_implicit::node_rows::a_node_pair_carries_however_it_is_turned`).

A curved partner is read with the wall written in a frame that turns with
the pair (`ssi::enclose::Seat`). A plane is not
(`ssi::residual::ImplicitForm::turns_with` answers `None`): the wall is
boxed along the world's axes and then read along the plane's normal, so on
a shallow wall the box's sides along the plane widen `φ` once the normal
is off a world axis.

## What was tried

Giving a plane a frame on its normal, by the same per-window seat, takes
about 20 lines. The pose above then reads, carries and certifies at rest in
all four poses of that row. Of the 579 section rows, 577 pass at 1e-6 and
at 1e-9, and two do not:

- `ssi::certify`'s
  `a_chart_constant_across_the_locus_refuses_on_a_net_that_is_not_one_point`:
  the wall's derivative across the locus is exactly zero in the world's
  axes, and only within rounding of it once turned, so the refusal no
  longer names the constant chart.
- `ssi::certify`'s `every_rung_reads_the_operands_one_build_of_each_cell`:
  a frame per window's station builds each cell once per station (1213
  builds for 257 cells). A plane's normal is the same everywhere, so one
  frame would serve the whole wall.

It was not kept: it moves every plane × spline certificate, and both rows
hold contracts.

## Done when

The shallow pose reads alike however it is turned, as a kind of
`a_node_pair_carries_however_it_is_turned`, with both rows above still
green, and the cost of the plane rows is reported before and after.
