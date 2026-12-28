---
id: a-tilted-cuts-tip-within-its-arcs-reach-of-the-drums-seam-is-read-from-neither-face
kind: issue
title: A tilted cut's tip within its arcs' reach of the drum's seam is read from neither face, so the bigger side refuses Departure
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P3
cost: M
---

## Finding

The unit drum, `z` from 0 to 1, cut by a plane through `(cos φ, sin φ, 0)`
that leans `ψ` off the wall. Of 70 cuts (14 places φ, ψ from 1e-1 to 1e-5) on
the gate's tip `ac6cd8c0a6` with `injective`'s `bowed` ported onto it, 66 finish
both sides. Without it 24 do. The four that refuse are φ 0.05 and 3.02, each at
ψ 1e-1 and 1e-2: the bigger side, `Uncertified { arm: Departure }`, wall `3v1`
against cut `9v1`, at the tip.

The drum's wall is seamed at φ 0 and π. In these four the tip is nearer the
seam than the cut's arcs reach (`acos(1 − tan ψ)`: 0.45 and 0.14 rad), so an
arc crosses the seam. At 1e-3 the arcs stop short of it (0.045) and the cut
finishes.

Being within reach does not always refuse. At ψ 1e-1, φ 0.32, 0.4 and 2.75 are
within it too and finish as built. The body at φ 0.4 is refused at the same pair
once turned about a generic axis (the wall and the cut asked alone, main's
base); the other two were not asked turned.

## Likely cause, not traced

`bowed_across` reads each part of a cell towards an end of the face's extent.
With an arc across the seam the extent's end is the seam, so the tip stands
inside the extent and a cell about it holds both horns on one lift. The slope
off the cut then has both signs, and nothing is read.

What would read it: the lines right of the tip end at the right arc and those
left of it at the left one, so each half could be read towards its own arc. That
needs the gap between the arcs shown to be off the face at every height of the
cell. Both arcs on one line would do as well: `ψ` is then
`½ψ″(u − u₀)(u − u₁)`, on the bend's side outside them.

## On a later gate the four finish (2026-12-24)

On the gate's tip `be8ea023f5` all 70 cuts finish both sides with `bowed`, and
these four finish without it too, so something the gate took in since
`ac6cd8c0a6` reads them, and not this reading. Which change was not looked for.

Left open for the turned body alone: a split asks its sides as built, and the
refusal at φ 0.4 above shows once turned. It was not asked again on that tip.

## Closed (2026-12-28)

The turned bodies were asked again on the gate's tip `964c5cc40d` with `bowed`:
all 70 cuts, both sides, at three turns about a generic axis, are embedded, the
one at ψ 1e-1, φ 0.4 among them. Which reading takes the tip there was not
traced.
