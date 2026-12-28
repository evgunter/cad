---
id: a-path-sweep-drops-the-tilt-of-a-checked-tangent-joint
kind: issue
title: A path sweep takes a joint checked tangent as exactly tangent, so a short leg puts the rest of the sweep off its path
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: pydoor/sweep-tilt
closed: 2026-12-26
pr: 11479
---

`path_legs` (`crates/editor-core/src/eval/wire.rs:7047`) emits nothing at a
`JointKind::Tangent`, taking the leaving leg to depart exactly along the
arriving one. Some doors declare a joint tangent after a check at the
tolerance `ε` over the leg's own arm. A leg of length `a` may then tilt by
`ε / a`. The path turns by that tilt and the sweep does not, so everything
after the leg is off by the tilt times its length.

Measured at `ε = 1e-9`, a unit square swept along `Line(2)`, `Tangent`, a
leg of about 1 mm, `Tangent`, `Line(10)`. The sweep answers ok each time,
and "off" is its end cap's centre against the path's own end:

| the 1 mm leg | off |
|---|---|
| `arc_to(End)`, its target 9e-10 off the ray | 1.8e-5 m |
| `arc_to(Bulge)`, tilted 9e-7 rad | 9.0e-6 m |
| `arc_to(Center)`, tilted 9e-7 rad | 9.0e-6 m |
| `continue_to`, its target 9e-10 off the line (measured before the verb went; now `line_to`) | 9e-10 m |

- **The straight case of a tangent arc** (`tangent_arc_geom`,
  `crates/profile/src/path.rs:4853`) draws the chord as a line when the
  target reads on the departure line, and then gives the departure
  reflected across that chord as the end tangent, which is twice the tilt.
  It needs no arc mode checked from a bound direction.
- **An arc whose own data fix its departure** (`Bulge`, `Via`, `Center`
  after `.tangent()`) keeps its own tangent at both ends.
- `line_to` after `.tangent()` is not affected: the leg after leaves
  along the carrier that both share, not along the short chord. (It runs
  on the kernel that `continue_to` was measured on.)

Two fixes that would each hold the whole path within a few `ε`: the
straight case hands on the departure itself, as `line_to` does; and an
arc leg of the sweep turns by the angle from the arriving tangent to its own
end tangent, not by its sweep alone.

## Closed

By PR 11479. The path says how it runs along each leg, between the
directions that its joints hold the leg to (`profile::Leg::course`), and
`path_legs` follows that. A checked arc keeps the circle it is drawn on
while that moves its end by no more than 10ε, and a flatter one keeps its
length. What stays is a long arc straight after a short leg
(`a-long-arc-after-a-short-leg-ends-off-by-the-slack-over-that-leg`).
