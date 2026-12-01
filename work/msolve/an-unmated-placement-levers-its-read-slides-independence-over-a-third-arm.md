---
id: an-unmated-placement-levers-its-read-slides-independence-over-a-third-arm
kind: issue
title: An unmated placement levers its read slides' independence over the copy's reach plus the read lines' feet, a third arm beside the fold's and the chart's
status: open
opened: 2026-12-01
priority: P3
cost: M
---


A placement with no mate and slides along read directions decides
their independence in `unmated_motion`
(`crates/editor-core/src/mate/value.rs`, `pub(crate) fn unmated_motion`
near line 1250; `independent(&heads, Vec3::unit_z(), arm, band)` near
line 1288). The arm it uses is built in `fold_with`
(`crates/editor-core/src/eval/wire.rs` near line 1068-1082) as
`Arm::of(copy's reach, lines(origin))`: the copy's reach plus the
farthest read line's foot from the space's origin. A datum's arm there
is `0.0` plus the feet. Unlike `arm_of`
(`crates/editor-core/src/mate/solve.rs`, `let slid` near line 1266), it
leaves out the written slides (`Σ|v.by|`), which `[placement.values]`
says the lever includes.

That is a third arm for the same verdict:
- a mated copy's settle levers independence over its fold's arm
  (`bundle_arm`);
- a datum's, over `bundle_arm(0.0, ..)` (wire.rs `fold_with`,
  `settled_over`);
- an unmated one, over this sum.

Open `[ev]` PR 8008 proposes deciding the slide verdicts at every
placement over one lever. Whichever reading lands, this site should
read it too, rather than its own arm.
