---
id: a-stretched-lines-restated-image-rounds-uncharged
kind: issue
title: A stretched line's restated chart image rounds once, and its carried certificate charges nothing for it
status: closed
closed: 2026-12-26
opened: 2026-12-14
priority: P2
refs: [a-lifted-rows-shift-rounding-is-charged-by-no-reader]
---


**The class.** When a rigid motion squares a line's direction
(`geom_core::UnitVec3::through_isometry` answering a length `k ≠ 1`),
`topo::transform` `map_isometry` stretches the line's parameter by `k`
and restates every stated chart image on it through
`geom_brep::Pcurve::stretched`. Each restatement rounds once:

- an `IsoLine`'s `rate / k`, and a linear `Harmonic` channel's `l / k`;
- a stated `General` net's knots, each `knot · k`
  (`geom` `NurbsCurve2::knots_scaled`), in an edge's `Chart` description.

A stored net row is not restated: it is dropped and derived again at
the door (`PcurveCache::stretched`), so its certificate is fresh. Every
other restated image reads at `k·t` a point that differs from the old
image's at `t` by a few roundings of its own size, and nothing charges
that difference. `PcurveCache::stretched` carries a closed-form row's
certificate verbatim ("its certificate states distances, which the map
keeps"), `EdgeCurve::carried` carries the edge's, and a finished body's
move carries its verdict without asking tier 3 again (`finish.rs`
`moved_and_asked`). So a carried certificate's `max_residual` is the
source image's, not the restated one's.

**Size, per squaring.** `k − 1` is a few `ε` (the squaring threshold is
`rounding_charge`, about `3.6e-15`), so one restatement shifts the image
by about `ε` times its coordinates and the parameter. A chain of moves
squares again every few dozen steps (median 78, the measurement in
`topo/tests/a_rotation_squares_a_line_direction_how_often.rs`), and each
squaring rounds again on top of the last, so the uncharged shift grows
with the number of squarings while the carried certificate stays the
source's.

**How it differs from `a-lifted-rows-shift-rounding-is-charged-by-no-reader`.**
That row is an additive whole-period shift applied at read time,
uncapped in `k`, and closed by a reader's tracked arithmetic. This one
is a multiplicative restatement stored at map time, bounded at a few
`ε` per squaring, and closed by a charge on the carried certificate.

**What a fix decides.** Whether the map adds the restatement's rounding
to the carried certificate's residual (a charge of the form
`rounding_charge(|image| + |t|·|p'|)`), or states that a carried
certificate holds up to its own rounding and the at-rest band absorbs
it. Both restating sites should take the same answer.

**Adjacent, unsure, and older than the stretch (review of PR 9225).**
A frame's axes are squared with the length discarded
(`geom-core` `linalg/rigid_motion.rs`, around :701 and :721), and a
cylinder's chart `v` runs along its axis, so a squared axis rescales the
chart's axial coordinate by the same few `ε` with nothing restating the
rows read along it. Not measured.

## Closed (2026-12-26)

Nothing is restated any more, so there is nothing to charge. A motion
changes no line's parameter
(`work/oneround/a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge.md`),
so its spans, stated images and rows are the source's to the bit
(`crates/sweep/tests/a_motion_changes_no_parameter.rs`). The adjacent
question about a frame's axes is the one `crates/geom-core/README.md`,
"A stored frame", answers: the frame is read as the rotation nearest its
axes, and a product steps back toward it.
