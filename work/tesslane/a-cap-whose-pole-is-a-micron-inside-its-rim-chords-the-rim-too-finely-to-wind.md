---
id: a-cap-whose-pole-is-a-micron-inside-its-rim-chords-the-rim-too-finely-to-wind
kind: issue
title: a ball's cap whose pole lies about a micron inside its rim chords the rim so finely there that its plane's triangles refuse UnresolvedWinding
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found by the reviewer of PR 10180 on a shelled cap, 2026-12-23. The cap
refuses before it is shelled too, so the shell is not what makes it.

## Measured

The unit ball from `ball_poled`, its pole at
`normalize(d·ρ·cos φ, d·ρ·sin φ, -0.3)`, `ρ = √(1 - 0.3²)`,
`d = 1 - 1e-6`, cut to `z ≥ -0.3` with a brick. With
`φ = 2π·k/18 + 0.0123` and ε 1e-9, the cap is cut at k = 4, 5, 6, 8 and 11
(the boolean refuses the other thirteen), and `mesh::tessellate` refuses
each, at chords 1e-2 and 1e-3 alike. The same poses refuse at ε 1e-12. At
ε 1e-6, every cap that is cut meshes. So does the pole on the rim itself
(`d = 1`).

At k = 11 and chord 1e-2:

```
UnresolvedWinding { unresolved: Unresolved {
  corners: [(-0.7231625969772766, -0.62212206063849,   -0.3),
            (-0.7231626328217498, -0.6221220189724159, -0.3),
            (-0.723162561132801,  -0.6221221023045621, -0.3)],
  height: 1.54e-15, allowance: 1.78e-15 } }
```

The three are consecutive points of the rim, 5.5e-8 apart. The rim's
chording follows the sphere's chart, whose azimuth turns half round within
a micron there, and the refused face is the cut's plane, which gets the
same points: three so close on a unit circle stand 1.5e-15 off a line.
`tessellate`'s refusal is typed and names the face.

The body shelled from it (`shell_open` at 0.01, sphere face open)
validates with the right volume and refuses the same way.

## Done when

The caps above mesh closed at both chords and at ε 1e-9 and 1e-12.

## A post and a ball refuse alike (2026-12-29, `e31cb30b31b`)

A post of radius 1 and height 2 about `y`, and a ball of radius 0.2 centred on
its wall at `(1, 0, 0)`, its pole tilted from the ruling toward the wall's
normal, so that the section arc runs by the pole at `0.2` of the tilt. The body
builds and `mesh::tessellate` refuses `UnresolvedWinding` at the chord of
`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`:

| ε | tilt | what does not mesh |
|---|---|---|
| 1e-9 | 1e-7, 1.3e-7 | ball `∩` post |
| 1e-9 | 1.6e-7, 1e-6 | nothing |
| 1.37e-12 | 7e-11 to 1.4e-8 | every operation in both orders |
| 1.37e-12 | 1e-7 | post `∩` ball, post `∖` ball, ball `∩` post |
| 1.37e-12 | 1e-6, 1e-4, 1e-3, 1e-2 | nothing |

At 1e-9 and 1e-7 the corners are `(1, -0.2, z)` to 2e-12, with `z` 3.0e-8,
3.7e-8 and -3.0e-8, `height` 1.08e-15 and `allowance` 1.81e-15: three points
of one line, as on the cap above. That it is the arc's chording that puts them
there is read off the corners and not traced.

P1: the solids and ε are ordinary, the body is sound, and it has no mesh.
