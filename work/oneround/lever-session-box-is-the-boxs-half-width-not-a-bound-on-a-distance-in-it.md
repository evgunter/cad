---
id: lever-session-box-is-the-boxs-half-width-not-a-bound-on-a-distance-in-it
kind: issue
title: Lever::session_box() is the box's half-width (1e3), not a bound from above on a distance in the box (up to 2√3·1e3), at every site that levers over it
status: open
opened: 2026-12-02
priority: P3
cost: M
---


Found by `formwords/unobservable-over-the-box`.

`Lever::session_box()` (`crates/geom-core/src/predicate.rs`, near line
890) is `SESSION_BOX_EXTENT`, 1e3: the box's half-width. The box bounds
each coordinate (`[tolerance.units]`), so it is a cube. A point in it
stands up to `√3·1e3` from the origin, and two points stand up to
`2√3·1e3` apart. A lever that a verdict "reads from above" (geom-core
README, "Float rounding") needs a distance at least as long as the one
it governs, so 1e3 understates by up to `2√3` where the verdict's
extent is two arbitrary in-box points.

`geom_core::tolerance::session_box_reach_from(d)` (tolerance.rs near
line 103) is the bound from above about a point `d` from the origin
(`√3·E + d`, each step rounded up). The datum and face-chart selections
use it (`mate::value::selection_reach`), and since this branch the
unobservable report does too (`Arm::over_the_session_box`).

Sites of `Lever::session_box()` in non-test code (grep, comments
excluded):
- `crates/editor-core/src/mate/value.rs` near 1064 (`read_back`'s chart);
- `crates/editor-core/src/mate/turn.rs` near 50 and 210;
- `crates/geom-core/src/linalg/rigid_motion.rs` near 1911;
- `crates/sweep/src/skin.rs` near 2379;
- `crates/pncad/examples/sweep_start_frame_and_roll.rs` (four);
- plus test rows in `mate/value.rs` and `rigid_motion.rs`.

Either the door's value should read from above (`session_box_reach_from`
of the point the verdict is about, or `2√3·E` for two arbitrary points),
or its doc should say it is a convention, a lever no larger than the box
itself, and which verdicts may use it.
