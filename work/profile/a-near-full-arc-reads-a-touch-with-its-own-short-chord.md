---
id: a-near-full-arc-reads-a-touch-with-its-own-short-chord
kind: issue
title: At the least tolerance, an arc of nearly a whole turn reads a touch with the short line that closes it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found while an endpoint-free arc's end was moved off its centre
(`crates/profile/src/path/verbs.rs`, `tangent_arc_leg`), and present before it:
the end rotated about the centre reads alike, draw for draw.

At ε = 1.37e-12 a two-segment loop, one arc of `2π − c` radians and the line that
closes it, builds and is then refused `NonSimple { kind: Touch }` between the two,
which meet only at their two joints. Of 200 sweeps with `c` from the value to 1.6
times it:

| c | radius 1 m | radius 100 m |
|---|---|---|
| 0.01 | 0 | 0 |
| 0.003 | 57 | 65 |
| 0.001 | 81 | 126 |
| 0.0001 | 98 | 174 |

At `c = 0.003` on a unit radius the line is 3 mm long and the arc turns away from
it at a millimetre's offset, a billion ε. At 1e-9 and 1e-6 no such loop is
refused: what refuses there is `ArcDiameterClearance`, in band, at a `c` where
the arc is within Kε of its whole circle.

The sweep is stored through `4·atan(tan(θ/4))` and the arc's span is read on an
apex made on its chord, whose rounding near a full turn is the radius's over
`cos(Δθ/4)` (`seg::span_excludes`), the cause
`work/profile/a-near-full-arc-of-a-far-centre-reads-a-crossing-clear-one-way-round.md`
gives for a far centre. That it is the cause here was not checked.

Pinned red:
`an_outlines_rounding_does_not_grow_with_its_length::a_nearly_whole_turn_validates_with_its_short_chord`.

**Done** when every such loop that clears `ArcDiameterClearance` validates at the
least ε.
