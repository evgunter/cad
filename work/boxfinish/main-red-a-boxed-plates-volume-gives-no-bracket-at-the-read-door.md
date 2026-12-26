---
id: main-red-a-boxed-plates-volume-gives-no-bracket-at-the-read-door
kind: issue
title: main red: a boxed plate's volume gives no bracket at the read door, on four boxes of six
status: closed
opened: 2026-12-24
closed: 2026-12-24
branch: boxfinish/a-boxed-plates-volume-gives-its-bracket
priority: P1
---


`sweep::all a_boxed_plates_volume_holds_every_members_exact_volume` (slow set)
is red at ε = 1e-9 on main `42074334802`, run alone there (2026-12-24, found by
PR 10008's slow run, whose own change does not move it: the same four lines come
back with it and without it).

| hole radius | depth | read | owed |
|---|---|---|---|
| `[0.09, 0.41]` | `[0.34, 0.66]` | `Outer`, no bracket | `Outer`, a bracket holding every member's volume |
| `[0.01, 0.49]` | `[0.26, 0.74]` | the same | the same |
| `[0.17, 0.25]` | `[0.34, 0.42]` | the same | the same |
| `[0.90, 0.98]` | `[0.5, 0.6]` | the same | the same |

The role is read right on all four. What is missing is the bracket:
`CertifiedEnclosure::door_bracket` of the role walk's sum is `None`
(`crates/topo/src/props.rs`, `volume_role_door_reading`). The box a millionth
wide each way, and the hole that refuses at its rim, still answer as the row
asks.

It is not the red of
`main-red-a-boxed-circle-refuses-its-own-profile-where-its-radius-moves-by-a-tenth`,
which names this test too: there the profile refused, PR 10177 cured that, and
the measured main holds the cure. The profile validates here and the volume is
walked.

**Not traced.** `sym::read::bracket` answers `None` where the value is not
certified, where a bracket the session held was moved, where nothing in the
expression moves, or where the first-order method declines or misses the value
(`crates/geom-core/src/sym/read.rs`). Which of them it is was not read, nor
which merge brought it: PR 10043's refusal hid the test's answer between
`3b9a1d506a` and PR 10177.

## Closed

It was the first candidate: the value is not certified. `cylinder_shape`
(`crates/geom-brep/src/props/curved.rs`, PR 9570) divides by the wall's
anchor's distance from the axis, whose plain interval holds zero over a box
this wide, so the sum's value is `(-∞, ∞)`, decorated `Trv`. No member
divides by zero. `sym::read::bracket` gave up on an invalid value before it
read the expression.

An invalid value's bracket is now its expression's alone, read with every
operation shown inside its domain at every member, as the sign read has done
all along (E12: a value that moves is read through its expression, its
validity and its range included). The row's expectation was right: over the
first box the door reads `[0.952, 2.821]`, and the exact range is
`[1.180, 2.623]`.

On main `82e7d7199` three boxes were red and not four: `r [0.90, 0.98]`
answers there, its value valid.

What a refusal prints is still the value's own reading:
`work/readreach/a-reported-measures-range-over-a-box-is-its-values-bracket.md`.
