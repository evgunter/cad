---
id: a-closed-splines-length-is-read-off-its-stored-opening-not-its-own-parameter
kind: unit
title: A closed spline's length bound is read off its stored opening, not in its own parameter
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: boxfinish/a-loops-length-is-read-in-its-own-parameter
pr: 10069
closed: 2026-12-23
---

`geom::carrier_speed::length_hi(carrier, a, b)` promises an upper bound
on the carrier's length between two of its parameters. For a closed
spline (`Curve3::Periodic`) `Kind::of` handed on
`PeriodicNurbs3::whole_loop`, the base opening in the stored data's own
sense, and `NurbsCurve3::length_upper_bound` then read `a` and `b` on it.
They are the loop's parameters. The opening knows neither that a loop run
back negates them nor that the loop goes on past its turn.

**Measured** on a loop of 23 knots, over 12 stretches, forward and run
back, at `f64` and `Interval` (the rows of
`crates/geom/tests/curves/a_closed_splines_length.rs`, which keep a loop of 9):
88 of 96 readings were below the stretch's length. The 8 that held are
the forward loop's stretches inside its base turn. On a loop run back
nearly every reading was zero; a stretch across the forward loop's seam
of 3.40 m read 1.47 m, and one of 2.84 m past it read 0.

**Review tier:** single, FULL, M (a bound that other proofs rest on).

**No body on main reads it wrongly.** An edge's readers are handed the
clamped view over its span (`geom_brep::EdgeCurve::carrier`), in the
loop's own parameter, and that view's length was always read rightly; no
reader of `stored_carrier` asks for a length. PR 10069 has the audit,
reader by reader. A loop handed straight to
`geom_brep::WedgeWalk::along_edge` was certified a crease whose sign
flips inside a span.
