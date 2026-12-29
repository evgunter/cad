---
id: a-meet-decides-a-sine-against-a-length-band
kind: issue
title: A cut (once Meet) decides its planes' parallelism as a dimensionless sine against a length band, with no lever
status: open
opened: 2026-10-10
priority: P2
cost: M
design: true
---


## What

`PoseDef::Meet` (`crates/editor-core/src/eval/wire/pose.rs:205`) decides whether its two planes meet with `UnitVec3::new(na × nb, DATUM_UNIT_NORM, band)`. That takes `|na × nb|` — the sine of the planes' angle, a pure number — as if it were a length (`geom-core`'s `UnitVec3::new` documents its norm as a length; a dimensionless direction is `UnitVec3::levered`'s, D4's θ·r form). So the decision does not scale with the model: measured by INTENT stage 3 A's dual review (R1), two planes 1 mm apart tilted 1e-8 are admitted and their line is placed about 100 km away (tilt 1e-6: about 1 km); the meet refuses `PoseDegenerate` only from a tilt near 1e-10 at ε = 1e-9.

## Why it is not fixed in A

The levered form needs an arm — a length over which the line's direction is consumed — and a meet of two planes has none to hand: the planes are unbounded, and the separation of their representative origins is itself a representative (and zero for two planes through one point, where the meet is perfectly defined). `eval::measure`'s parallel test levers at the operands' extent, which a pose read off a face could supply but an `InFrame` plane cannot. Choosing the arm is a design question, not a one-line change.

## Fix shape

Either the meet's readers supply the lever (a construction consuming the line over a known extent), or the meet decides the consequence directly — the line's offset `|nb·(ob − oa)| / |na × nb|²` against a reach — rather than the bare sine. The coset table's parallel decision (`crates/editor-core/src/mate/coset.rs`, levered at the mate's `Arm`) is the precedent. Add the row to `docs/predicate-dimension-audit.md` when it lands.

## 2026-12-25 — `Meet` is now the line of a cut (PR 11087)

`PoseDef::Meet` is retired: the axis two planes meet in is
`PoseDef::Cut { pose, by }` read through its `Line`, by the same code (`meet`
in `definition`, `crates/editor-core/src/eval/wire/pose.rs`). What this row
finds holds of it unchanged. It holds of the other three cuts too: whether an
axis or a flag's line crosses a plane is the sine of their angle, decided the
same way (`crossing`).

**And the line it admits is off its own planes.** Measured by PR 11087's
reviewer on two planes `2e-8` apart in angle: the foot of the cut's line stands
ten times the tolerance off the first plane. The closed form divides by the
square of the sine, so its rounding grows as the planes near parallel. The
formula is main's, unchanged by that PR. Whoever chooses the lever here has
this row too: where the cut is admitted, its foot is to lie on both planes.

## Read 2026-12-26 (nothing run)

Still so for both: `meeting_line` takes the length of `na x nb`, and
`crossing` the length of `n * (d . n)`, each against the plain linear band
(`eval/wire/pose.rs`).

One case is not hurt by the rounding: where `meeting_line`'s `claimed` answers
a line both planes hold by construction, the foot is that line's point nearest
the origin, with no division by the angle. Its docs say the direction is still
the solve's, so the bare-sine decision applies there too. `crossing` has no
such arm, and divides by `climb` once, where the row's "square of the sine" is
the two-plane form.

## 2026-12-29: three more cuts, and one lever

A flag cut by an axis is decided the same way, by the length of the cross of
the two directions, and places its origin by a quotient by that length squared
(`nearest_the`). An axis and a pivot taken with a direction are decided so too
(`towards`), and then once more at the placement, where the copy's arm over
the sine is held to the run's rounding reach (`mate::solve::holds_its_turn`,
fed by `turned_across`). That second decision is the lever this row asks for,
for one reader of two of the cuts. A datum or a profile's frame built so is
not asked it, and neither are the other cuts at a placement.
