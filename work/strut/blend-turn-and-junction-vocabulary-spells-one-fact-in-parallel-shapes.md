---
id: blend-turn-and-junction-vocabulary-spells-one-fact-in-parallel-shapes
kind: issue
title: blend's turn and junction vocabulary spells one fact in parallel shapes
status: closed
opened: 2026-11-29
priority: P1
cost: M
closed: 2026-11-29
pr: 7878
branch: strut/turn-vocabulary-one-shape
---


Found by the style review of PR 7867 (the chain model leaves
`blend/battery.rs`). The move put these shapes side by side in three files.
The review saw them there and left them alone, because each one is a
redesign rather than a move.

## 1. One turn outcome, three enums

A turn's outcome (its feet coincide, or one band overruns the other) is
spelled three times:

- `crates/sweep/src/blend/battery.rs:2126` `TurnVerdict::{Mitre(margin), Overrun { far }}`
  is the decision.
- `crates/sweep/src/blend/band_end.rs:73` `TurnRunOut::{Mitre(Coincidence), Overrun(Overrun)}`
  is the decision plus its payload, stored as `Turn::run_out`.
- `crates/sweep/src/blend/band_end.rs:147` `BandEnd::{Mitre(Box<Turn>), Overrun(Box<Turn>)}`
  is chosen from `turn.run_out` (`battery.rs` `corner_at`, ~:2810).
  Its only match, `battery.rs:1892` in `run_battery_for`, collapses both
  arms into one (`BandEnd::Mitre(turn) | BandEnd::Overrun(turn)`). So the
  split is redundant with `Turn.run_out`, and `BandEnd::Turn(Box<Turn>)`
  would carry the same fact once.

## 2. `TurnReading` is `Turn`'s pre-verdict twin

`battery.rs:2184` `TurnReading` holds `shared`, `others`, `out`,
`crossing`, `feet`, `gap`, `chords` and `ends`. `turn_at` (`battery.rs:2063`)
destructures it, then copies `shared`, `others`, `out` and `crossing` into
`Turn` (`band_end.rs:47`) field by field. Either `Turn` should hold the
reading, or the reading should be the shared part of the two, so that the
geometry has one name.

## 3. Two homes claim "what a junction is"

- `crates/sweep/src/blend/junction.rs:1-7`'s header calls the module "the
  one home of what [a junction] is and of its moves".
- `battery.rs:2920` `JointVerdict` is documented as "**What a junction of
  an open chain is**, read once for every reader".
- The `Junction` type itself is `crates/sweep/src/blend/chain.rs:110`.

The three are different facts: junction.rs covers a band passing between
two links on different supports, `JointVerdict` covers whether a junction
is a planar joint, and `Junction` covers where two links meet in a chain.
The headers should say which fact each one holds, and junction.rs's "one
home" claim should be narrowed or made true.

## 4. Near-homonyms

`chain.rs:401` `break_at_turns` (the structural split) and `battery.rs:1731`
`broken_at_turns` (predicate 4, then the split) differ by one inflection.
A reader has to open both to learn which one decides. A name that says
what `broken_at_turns` decides (for example `split_at_decided_turns`)
would separate them.

## 5. To look at while there

- `crates/sweep/src/blend/open/end_face.rs:350` `CycleReading::{Crossing, Inside, Bound}`:
  check whether it is another decided-sign shape spelled locally. Its
  readers are `surgery.rs` ~:2466-2490 and ~:3067-3097.
- `BandEnd::Patch(Option<MixedVertex>)` (`band_end.rs:152`) is unpacked
  only to be collected into `BatteryVerdict::mixed: Vec<MixedVertex>`
  (`battery.rs:1897`, the field at ~:304). Check whether the verdict
  should carry the mixed corners directly.

Cost M: the turn collapse touches the battery, `reach.rs` and the
open plans. The rest is renames and headers.

## Closed

PR 7878. `BandEnd::Turn` replaces `BandEnd::{Mitre, Overrun}`, and
`turn_verdict` returns the decided sign (`geom_core::Decided`), so
`TurnRunOut` is the one spelling of mitre against overrun. `TurnMeet`
is the geometry both `TurnReading` and `Turn` hold. The predicate-4
pass is `split_at_decided_turns`. `chain::Junction`, `JointVerdict` and
`blend/junction.rs` each say which junction fact they hold.
`CycleReading` and `BandEnd::Patch` stay, for the reasons the PR gives.
