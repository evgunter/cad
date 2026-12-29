---
id: a-torus-less-a-coaxial-cone-refuses-edge-in-face
kind: issue
title: The torus less a coaxial solid cone crossing its tube refuses EdgeInFace, while the five other runs of the pair build
status: open
opened: 2026-11-23
priority: P2
cost: M
---


Found by PR 7395's fix pass, in a row the dual review asked for.

## Measured

`crates/sweep/tests/a_cone_on_a_torus_meridian_in_every_order.rs`
`a_coaxial_cone_against_the_torus_ends_as_pinned` uses the torus
`R = 2`, `r = 1` about `y` and the solid cone `(0, 0), (3, 0), (0, 3)`
revolved about `y`. The cone's wall crosses the tube, and its base
disk lies in the torus's equator plane. In CI on PR 7395 (head
`7362e37602`), at the default ε, 1e-6 and 1e-12 alike:

- ∪ and ∩ build in both orders;
- cone ∖ torus builds;
- torus ∖ cone refuses `BooleanError::EdgeInFace`.

The row pins that outcome. The `EdgeInFaceGap` was not read: the pin
records only the variant. That gap says whether this is a parting not
built (a limit) or the kernel's own defect.

## What the taker owes

Read the gap. If it is a defect, fix it. If it is a parting not built,
name the parting and file it where the parting lives. Then re-pin the
row to the outcome, and hold a built ∖ to an independent volume, as
the meridian row's ray oracle does.

## 2026-12-07 — the gap read (HELDRECORDS `rim-wrap`)

On main `35edaedac` the gap is `EndOnBoundary`: an end of the edge the
parting reads touches the inside of an edge of the torus face. The cone's
base rim is the torus's outer equator (`ρ = 3`, `y = 0`). On
`heldrecords/rim-wrap` (PR 8688) that touch rests on a vertex of the
boundary, and the gap is now `Shared`, read after the parting's `mef`
and its boundary arm and before any joint. The rim
is a closed edge joined at both ends to that vertex, but the face's
ring holds only one of its two copies. That is not the configuration the
parting divides a face along (a ring passing the vertex twice, the edge
and its twin), so it is a parting not built, refused typed. Taking it
further without that guard tripped `floors`' "edge of a parting bounds
no face of its floor" (an `unreachable!`), so the guard stays until a
lane reads what this pose's rim is to the torus face.

## 2026-12-28 — why the ring held one copy (BOXFINISH)

The cone's base rim is alone in its loop on the base disk. There the parting took the outline of
its two-edge face from a run that leaves the rim out, so the torus's face got one copy of the two
(`work/boxfinish/a-circle-alone-in-its-loop-is-parted-with-one-edge-left-out.md`). With both, the
face divides along the rim, and the gap is `PartsTouch`: the torus less the cone is two pieces, the
half of the tube below the equator plane and what is left of the upper half outside the cone, which
touch along the rim. That is the census's limit
(`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`), and the parting itself
builds here.
