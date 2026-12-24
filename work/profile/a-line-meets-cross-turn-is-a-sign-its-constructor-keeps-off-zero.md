---
id: a-line-meets-cross-turn-is-a-sign-its-constructor-keeps-off-zero
kind: issue
title: LineMeet::Cross.turn is a Sign its one constructor keeps off Zero, and the path door's reader answers a None it cannot meet
status: open
opened: 2026-12-05
cost: E
priority: P4
---


Found by BOXFINISH's arc-turn lane (branch `boxfinish/arc-turn`), in
its sweep for a `Sign` field or parameter whose `Zero` its one
constructor excludes.

`geom_core::LineMeet::Cross.turn` (`crates/geom-core/src/line2.rs`,
`LineMeet`, line 35) is a three-valued `Sign` documented "the decided
sign of `det`, never `Zero`": `Line2::meet` (line 133) returns
`LineMeet::Parallel` on a `Zero` before it builds a `Cross`. Its two
readers therefore carry what they cannot meet:

- `profile::path`'s fillet door (`crates/profile/src/path.rs`, the
  `LineMeet` match near line 5097) re-encodes `Parallel` as a
  synthetic `Sign::Zero` and reads both arms through
  `sugar::turn_side` and `sugar::turn_sense`, whose `None` is that
  synthetic zero: the refusal is the `Parallel` arm, spelled through a
  sign.
- `topo::chart_region` (`crates/topo/src/chart_region.rs`, the
  `LineMeet` match near line 3525) reads `turn` as `d_sign`.

Row 0: a two-valued type exists (`geom_core::NonzeroSign`, which
`sugar::turn_side` already maps to). `Cross { turn: NonzeroSign }`
makes `Zero` unwritable there, and the path door answers `Parallel`
by name rather than through `turn_side`'s `None`. The change is local
to `line2.rs` and its two readers. geom-core's `line2.rs` is on no
program's territory; filed here because the profile door is the
reader that carries the convention.

**A sibling one step on** (the same sweep's second pass, at a sense
held as a scalar rather than a `Sign`): the `σ` that `turn_side`
returns reaches `fillet_arc_carrier` (`crates/profile/src/path.rs`)
as `sgn: T`, a parameter that admits any number where its doc says
"the literal ±1". With the turn two-valued at `LineMeet`, the door
can hold the sense as `geom_core::ArcSweep` (whose `sign` is the
literal ±1) and take the scalar from it where the carrier is built,
as `sugar::ArcCarrier` now does with its leg's `sweep`.

**2026-12-24, tracker clean-up.** Banded P4, cost E: a type made tighter, with no wrong answer.
