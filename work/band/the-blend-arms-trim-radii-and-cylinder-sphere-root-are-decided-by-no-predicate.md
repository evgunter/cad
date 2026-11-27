---
id: the-blend-arms-trim-radii-and-cylinder-sphere-root-are-decided-by-no-predicate
kind: issue
title: Two arm sizes and one root are decided by no battery predicate: the sphere trim s·R/offset, the frustum's cylinder foot, and the cylinder × sphere centre's root
status: open
opened: 2026-11-27
---


Filed by GERM's S2 lane (`germ/sizes-s2`), the residue of
`the-blend-arms-mint-conics-before-a-predicate-reads-an-oversized-radius`,
which S2 closes.

## Measured

Since S2 every size an arm computes goes through `geom_core::Size`'s
mint as it is computed (`sweep::blend::arms::sized`), so none of the
three can panic any more: a NaN, an overflow or an exact zero is the
arm's typed refusal, `BlendError::ComputedSize`. What none of them has
is a battery decision. The arm refuses a value no predicate classified,
so a value a hair from zero, or a root whose argument rounds below zero
while the room reads positive, reaches the request as the mint's refusal
and not as a margin on the band.

- **The plane–sphere sphere trim** `sphere_trim_r = s·R/offset`
  (`arms::plane_sphere_blend`): `fillet3_ball_room` decides `s² > 0`,
  and nothing decides the trim's radius.
- **The chamfer frustum's cylinder foot** (`arms::chamfer_frustum`, its
  `trim(foot_b)`): `R_rim + distance·(inward·radial)`. The plane foot is
  `fillet3_face_clearance`'s expression (`battery::frustum_arm`), and the
  cylinder foot is decided by nothing.
- **The cylinder × sphere centre's root** (`arms::sheet_center`'s
  line × circle arm, `√(1 − D/b²)`): the room `fillet3_ball_room` decides
  is `offset − |(centre − line)·normal|`, the same quantity in real
  numbers and a different expression in floats. The float model in the
  closed row (`R = 10`, `a = 9.99999987393`, `z₀ = 0.0015878916814147106`,
  `r = 9.999999880233501`) reads the room `+1.13e-7` and the root's
  argument `−5.6e-14`. That is now a NaN centre refused at the mint, not
  a panic.

## What a fix has to supply

A decision for each, or a re-posing of each on a factor some predicate
already decides: the trim radius on the room's own factors, the
cylinder foot under `fillet3_face_clearance` beside the plane foot, the
root on the room's factors.
