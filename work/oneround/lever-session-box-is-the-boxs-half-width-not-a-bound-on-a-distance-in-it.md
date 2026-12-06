---
id: lever-session-box-is-the-boxs-half-width-not-a-bound-on-a-distance-in-it
kind: issue
title: Lever::session_box() is the box's half-width (1e3), not a bound from above on a distance in the box (up to 2√3·1e3), at every site that levers over it
status: closed
opened: 2026-12-02
priority: P3
cost: M
closed: 2026-12-04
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
use it (`mate::value::selection_reach`). The unobservable report reads
the box's diameter, `2√3·E`, as that function about its own far corner
(`Arm::over_the_session_box`).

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

The box lever is spelled four ways today, each by hand:
- `Lever::session_box()`, `E`;
- `session_box_reach_from(d)`, `√3·E + d` from above
  (`mate::value::selection_reach`);
- `Arm::over_the_session_box(times)`, `times` × the diameter
  (`crates/editor-core/src/mate/coset.rs`);
- the test row `a_selected_charts_pole_band_is_levered_at_the_session_boxs_reach`
  in `crates/editor-core/src/mate/value.rs` (near line 2144), which
  spells its arm `session_box_reach_from(offset) + offset` by hand
  rather than through the door the code it tests reads.

One door, or one module holding each reading with the verdicts it
serves, would leave one place to change when this is settled.

## Closed

A duplicate of `the-session-box-lever-is-the-boxs-half-side-where-its-far-corner-stands-root-three-times-that` (opened 2026-12-01, P2), which now carries this row's evidence. Nothing built.
