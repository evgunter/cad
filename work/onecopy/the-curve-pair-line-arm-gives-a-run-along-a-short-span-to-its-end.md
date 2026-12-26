---
id: the-curve-pair-line-arm-gives-a-run-along-a-short-span-to-its-end
kind: issue
title: the curve-pair table reads two lines' run along a short span as a meeting at its end, so the run is lost
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-24
---

Found by the differential of census pass 5's line reading against
`geom_brep::curve_pair::meet` (branch `onecopy/census-line-pairs`, probe
commit `797e9c8fd9`). Measured on `8636efbd3`.

**The shape.** A short line span lies wholly within ε of a long one, and
the long one's far part leaves it by more than the band (a short rise of
0.3 ε under a long rise of 90 ε, say). The two share a run the whole
length of the short span: up to 5.8e7 ε in the random draws, centimetres
at ε = 1e-9. `line_line` (`crates/geom-brep/src/curve_pair/pose.rs`)
asks `one_line` of both whole spans, which fails, so the pose is a
crossing. The end rule (`joined_to_ends`) then gives that crossing to an
end of the short span, and `meet` answers no interior meeting and no run.
C5 (`crates/geom-brep/README.md`, "Two curves") says that a meeting is a
point or a longer run, so the run is the answer.

**What it costs, run on a body.** With tier 3's
`census::line_overlap` answered by the table (`CLP_TABLE=1` on the probe
commit),
`crates/topo/tests/a_doubled_line_does_not_revert.rs::a_sliver_corner_refuses_unrecorded_on_one_line_and_finishes_at_an_in_band_angle`
fails at its first pose: the 15 ε arm at 3° finishes (`Ok(Tier3)`) where
it must refuse `UnrecordedContact`. The loss is silent, and it is
what stops the census's line readings moving onto the table. Which other
readers of `meet` lose such a run on main was not looked at.

**Direction, not decided.** Answer a run where the lines are level over a
definitely positive overlap of the two spans and within the zero there,
in place of `one_line` over both whole spans. That widens what
`Pose::Coincident` claims to every reader of it.
`a_shallow_corner_is_no_one_curve` must stay a crossing. The arcs' cousin
is `two-arcs-of-one-circle-sharing-a-short-run-read-as-not-meeting`.
