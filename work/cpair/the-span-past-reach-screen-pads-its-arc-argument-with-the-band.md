---
id: the-span-past-reach-screen-pads-its-arc-argument-with-the-band
kind: issue
title: Span::past_by reads chord − m₋ against the band where the arc argument needs only chord > m₋, and its run-end screen was not checked for the band's edge
status: open
opened: 2026-12-15
priority: P3
cost: E
---


Found by the clear-screen unit's sweep (PR 9388, 2026-12-15), along with
a gap its review named. Neither was measured. This is a reading of the
code.

## The reach arm pads its arc argument with the band

`Span::past_by` (`crates/geom-brep/src/curve_pair/span.rs`, ~1128)
clears an end of the span as out of reach by deciding
`curve_pair_span_past_reach` on `Margin::of(chord.norm() − reach)`
against the band. A Positive verdict there says `chord − m₋ ≥ e`. The
argument in its own doc comment needs only `chord > m₋`: a chord is at
most the arc it spans, so the arc to the end is longer than the reach.
The band adds a pad of `e` that the argument does not ask for. The reach
`m₋` (`pose.rs` module docs, "The gap's lower bound") already carries
`e` in `σ_w + e`.

This is not on the band's edge by construction. `past_by` runs only
where `place` reads `q` Past the span, so the chord is not zero. At zero
slack and `s = 1`, though, `m₋ = e`, so a chord just past the end reads
in band. A non-Positive reading is not only a screen falling through:
it feeds the `curve_pair_span_past_reach_straddle` against the
`curve_pair_span_end_chord` upper. So the verdict it records matters
downstream.

Owed: say whether the reach arm is a proof's inequality
(`prove(chord − m₋)`) or a gap read against the band. If it is the
latter, write down what `e` stands for beyond `m₋`.

## The run arm was not checked for the band's edge

In the same loop, the run arm (`curve_pair_span_run_end`, ~1147) decides
`Margin::of(clear − bend − bend)` against the band and reads only
Positive. Here `clear` is `other.clearance(end)`, a closed-form lower
bound. Nobody determined whether this margin can sit at `−e` by
construction, the shape `curve_pair_pose_clear` had. For example, an
end on the other carrier (`clear ≈ 0`) with a bend tied to `e` would
read `−2·bend`. If it can, the two lanes log it differently there.

Owed: work out the bend's range at an end on the other carrier. Clamp
the floor at zero, as `Polish::closest` and `curve_face/cross.rs`'s
`nearest` do, if the bend can reach `e/2`.
