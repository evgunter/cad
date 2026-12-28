---
id: the-blend-arms-trim-radii-and-cylinder-sphere-root-are-decided-by-no-predicate
kind: issue
title: "Two numbers the blend arms compute are decided by no battery predicate: the plane–sphere arm's sphere trim radius s·R/offset, and the sheet reduction's line × circle centre"
status: open
opened: 2026-11-27
priority: P2
cost: M
---


Filed by GERM's S2 lane (`germ/sizes-s2`), the residue of
`the-blend-arms-mint-conics-before-a-predicate-reads-an-oversized-radius`,
which S2 closes.

## Measured

Since S2 an arm returns a record of numbers, and a size it computes
rides that record unminted to the post-battery mint
(`sweep::blend::arms::Regulated::mint`), so every predicate on the link
decides first and nothing panics. What these two numbers lack is a
battery decision of their own:

- **The plane–sphere sphere trim** `sphere_trim_r = s·R/offset`
  (`arms::plane_sphere_blend`): `fillet3_ball_room` decides `s² > 0`,
  and nothing decides the trim's radius. A value no predicate classified
  reaches the request, if every predicate passes it, as the mint's
  refusal (`BlendError::ComputedSize { Trim }`), not as a margin on the
  band.
- **The line × circle centre** (`arms::sheet_center`, `√(1 − D/b²)`):
  the room `fillet3_ball_room` decides is `offset − |(centre −
  line)·normal|`, the same quantity in real numbers and a different
  expression in floats. The float model in the closed row (`R = 10`,
  `a = 9.99999987393`, `z₀ = 0.0015878916814147106`,
  `r = 9.999999880233501`) reads the room `+1.13e-7` and the root's
  argument `−5.6e-14`, a NaN centre.
  - On the coaxial arm (`Meridian::blend`) the NaN reaches predicate 3
    as a poisoned spine margin and escalates.
  - On the ruled arm (`Ruling::blend`) no size is involved: the
    cylinder's radius is the ball's, and the NaN centre reaches the
    cylinder's frame, read by predicates 2 and 6 as poison where they
    read it, with no decision of its own.

The chamfer frustum's cylinder foot, which the closed row also named,
is not one of these: the foot is the rim moved along the axis, so its
radius is the rim circle's own.

## What a fix has to supply

A decision for each, or a re-posing on a factor some predicate already
decides: the sphere trim's radius on the room's own factors, and the
root on the room's factors.

## Merged from `the-plane-sphere-blends-contact-circle-is-decided-by-no-battery-predicate` (2026-12-24, tracker clean-up)

*The plane–sphere blend arm's contact circle sphere_trim_r = s·R/offset is decided by no battery predicate, so an in-band contact circle passes the battery and fails later at certification*

Found by the further designer on GERM's raw-radii fork (PR 7645), reading `crates/sweep/src/blend/arms.rs` (`plane_sphere_blend`). Not reproduced. The battery's headline ("if the battery passes, construction cannot fail") is broken for this size: an in-band `sphere_trim_r` passes P1–P6 and is refused later by certification as a non-forward span, under the wrong name and after the battery. The fix is a battery decision on this size at its own lever. Under PR 7645's `[sizes]`, the contact circle is minted after the battery.

Signed: (GERM orchestrator)
