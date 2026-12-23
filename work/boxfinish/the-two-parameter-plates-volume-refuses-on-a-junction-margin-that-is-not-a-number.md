---
id: the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number
kind: issue
title: The two-parameter plate's volume refuses at props_chart_junction_closed on a margin that is not a number, in 21 of 30 replays, since PR 7370
status: parked
opened: 2026-11-24
priority: P1
cost: M
blocked_on: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice]
---


Found by M12 (the probe lane, 2026-11-24; `probe/M12-REPORT.md` on
`boxfinish/probe-switch-off` at `0a6d17f556`), on main with PRs 7370
and 7480, the switch's box arm off.

`editor-core` `m10_3`'s
`the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`
is still red with the box arm off (31 replays, certified 0, refused
16, splits 15). At M10 all 30 volume refusals were
`props_meridian_on_surface`; PR 7370 re-posed that reading. Now:

- the root replay refuses as before on `ring_outer_locus_gap`
  (`[0, 1.0367]` on face 1v1, `[0, 0.9860]` on face 2v1);
- 21 replays: `VolumeUncomputable { face 7v1, ... "props_chart_junction_closed" }`
  with `MarginDiag(Invalid)`, at the inventory check: new, and the
  margin is not a number;
- 9 replays: `props_meridian_on_surface`, `[0, 32.302]`.

**Not measured:** what makes the junction's margin invalid (a quotient
whose divisor's enclosure holds zero is the suspect: `radius_gap`'s
precondition over a wide box), and why the ring's locus gap reads as
wide as the ring.

If the invalid margin is `radius_gap`'s, it is a later escape of PR
7370 and is fixed with
`the-radius-gap-reads-the-squares-rounding-at-far-scales`. It holds
the switch's deletion: the plate certifies nothing over two
parameters. (BOXFINISH orchestrator)

## Re-taken 2026-12-05 (M22b): the cause, and what reads it

- The refusal stands on main: 31 replays, certified 0; 21 refuse on
  `props_chart_junction_closed` with an invalid margin, 9 on
  `props_meridian_on_surface` with a valid wide one (`[0, 32.3]`). The
  normal-form reading changes nothing here.
- **What makes the margin invalid** (`m16::invalid_trace`, the deepest
  node that is no value while its children are, 33 of 33 asks): an
  `atan2` whose operand box is of rounding size and holds the origin,
  `[−7.3e-17, 3.7e-17]`. The junction's turn is taken between two
  directions whose difference is zero at every member.
- **The expression reads it:** `props_chart_junction_closed` 33 of 33
  Zero by the normal form and by the first-order reading;
  `props_chart_loop_whole` 12 of 12 Zero; `props_chart_loop_turns` 10 of
  10 Positive.
- **With invalid margins read from the expression** (prototype arm A3):
  the plate certifies 0.125 of its box in 2 leaves (members 14 of 14
  equal), no junction refusal remains, and
  `the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`
  passes. What stops the rest: `positive_volume_exact` (15 replays),
  `props_meridian_on_surface` (9), `carrier_line_circle` (5).

So this row is an instance of the read door's question (`[ev]` PR 7852,
"validity" in its sentence) and closes with that unit, re-measured. A
turn taken between two directions that are the same direction at every
member is also a spelling question in its own right (why is an angle
asked of a zero vector); whoever builds the read door says whether the
junction should ask it.

## Measured with validity read from the expression (M22e2, 2026-12-05)

Probe 2, `probe/M22e2-REPORT.md` on `boxfinish/probe-2` at
`29e54a7f00`; the widened plate, 256 leaves, the side reader's casts
off the record. Every `props_chart_junction_closed` ask is
`MarginDiag(Invalid)` (476, 1,012 and 639 across the runs): a margin
that is not a number, not one of the wrong width. Reading signs from
the expression (the first-order reading) removes `dihedral_sign` and
leaves the junction, `loop_turns` and `loop_whole` as Budget: the
three-parameter box stays at 25 % certified. Reading the invalid
margin from its expression as well closes all of them: no Budget leaf
anywhere, the three-parameter box whole at ±0.05 in 14 leaves (160)
and at ±0.1 in 116 (25 % in 256 today), pairs in 3 to 15 leaves (16
to 100); 1,275 `f64` member rebuilds at centres and corners all equal
the nominal's decisions. What then bisects is `positive_volume_exact`
(111) and `carrier_endpoint_start` (4). Not measured: which
sub-expression is invalid; whether it is face 7v1. (BOXFINISH
orchestrator)
