---
id: the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number
kind: issue
title: The two-parameter plate's volume refuses at props_chart_junction_closed on a margin that is not a number, in 21 of 30 replays, since PR 7370
status: dispatched
opened: 2026-11-24
priority: P1
cost: M
branch: boxfinish/place-node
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

## 2026-12-20: re-taken after the two doors

**MOVED.** The plate still certifies nothing over two parameters with
the switch's box arm off. The junction's margin is still not a number
in most replays, and the root now stops at the profile, not at the
ring's locus gap.

Re-taken as M12 took it, on main `3cee88e99a`, ε 1e-9. The switch's
box arm was turned off as the probe does: `impl AtRestPolicy for
Interval` and `for Sym<T>` take the `f64` arm's `Leaf`, `TAKE_FINISHES`,
`leaf_completed`, `leaf_assembled_completed`, `leaf_as_finished` and
`take`, so a leaf is finished at the door. Editor-core compiled with
nothing else changed. A print at `drive::classify_replay`'s deciding
node named each replay's first escalation. Both edits were local and
reverted, with no production code left.

`editor-core` `m10_3_driver_interval::the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`:

| | M12 (2026-11-24) | M22b (2026-12-05) | main now |
|---|---|---|---|
| receipt | 31 replays, certified 0, refused 16, splits 15 | the same | the same: certified 0, refused 16 (`Budget(Leaves { max_leaves: 16 })`), splits 15 |
| the root | `ring_outer_locus_gap` `[0, 1.04]` | the same | `carrier_line_circle` (node 13, the profile), `[−0.308, 0.0118]` |
| `props_chart_junction_closed`, `MarginDiag(Invalid)`, face `7v1`, check `Inventory` | 21 | 21 | 17 |
| `props_meridian_on_surface` | 9, `[0, 32.3]` | 9 | 9, e.g. `[0, 0.363]` on `x ∈ [−0.16, 0]` |
| `carrier_line_circle` | none | none | 5 (the root and four leaves) |

So the read door does not lift the junction: its margin is no number
(an `atan2` of a rounding-size box holding the origin, M22b), and the
door reads a margin's sign on the intersection of its value's
enclosure and its expression's (`sym/read.rs`), which an invalid
value does not reach. The test is red with the box arm off. It was not re-run here with
the switch on.

The stop: `geom_brep::props::closure::require_junction_closed`
(closure.rs:94), `decide("props_chart_junction_closed", gap.hi, band)`,
over the whole box `x, y ∈ [−0.16, 0.16]` and every leaf down to a
quarter of it.

**The smallest unit that would close it:** read an invalid margin on
its expression (M22e2's arm A3, which certified the plate in 2 leaves
and passed this test), or have the junction not ask an angle of a zero
vector (M22b: the two directions are the same at every member). The
first is the read door's own open question ("validity" in ERROR-DESIGN
E12's sentence, `[ev]` PR 7852), so it needs a design fork. The second
needs none: it is the junction's spelling, a turn asked only where the
two directions differ. Then re-take: M22e2 says what bisects next
(`positive_volume_exact`, `carrier_endpoint_start`), and now
`carrier_line_circle` at the root.
