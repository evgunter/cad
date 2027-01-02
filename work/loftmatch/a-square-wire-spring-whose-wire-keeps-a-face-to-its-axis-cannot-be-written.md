---
id: a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written
kind: issue
title: a square-wire spring whose wire keeps a face toward its axis cannot be written: every sweep carries the rotation-minimizing frame
opened: 2026-11-03
priority: P1
cost: M
status: closed
closed: 2026-12-29
pr: 12147
---

## Finding

It should be possible to write an ordinary square-wire compression
spring: one whose wire keeps a face toward the coil's axis all the way
up, so the wire twists about its own path as it climbs. Today it is
not. This row records the need and decides nothing about how it is
met.

Every path sweep carries the author's start frame by the
rotation-minimizing frame (`crates/sweep/README.md:266`
`[sweep.frame]`), which turns about no tangent. On a helix of angle
`α` that frame rolls against the helix's axis by `2π·sin α` a turn.
It is the shape of a rod bent into a coil without twisting it, not the
shape of a coiled spring. The README states the spring as out of the
law's reach (`crates/sweep/README.md:320`–`324`: "a frame held to
something other than the path, which is placement vocabulary and not
this law"). The author owns only the start placement
(`demos/tour/src/projectbox.rs:127` `spring`, which hands
`sweep_body` a start frame and nothing else), so no spelling of the
call yields the spring.

The tour's spring shows it. The projectbox cell's square wire rolls
about 196° over its six turns. Its outer face turns to a corner around
the second and fifth turns and comes back about 16° off at the top. In
the FreeCAD lane's thumbnail (`demos/renders-freecad/projectbox.png`)
the spring's four wire edges spiral across its faces. At that size the
spring reads as broken. It is not: its STEP export imports into OCC
valid (6 faces), and the OCC mesh at FreeCAD's default deviation is a
clean coil (checked 2026-11-03).

The need was noticed when the frame law was weighed
(`work/carve/sweep-frame-is-a-minimal-rotation-from-the-start-tangent.md:121`–`125`,
"Consequences to show Ev"; `work/carve/log.md:599`) and parked "on
the D10 hold". No row carried it until this one.

## Suggested demo: a spring comparison cell

Take the spring out of the project box and give it its own montage
cell that shows the two springs side by side:

- the spring the sweep makes today: no twist about its path, so its
  wire rolls against the axis and looks odd;
- the normal spring: its wire twists about its path and keeps a face
  toward the axis.

The comparison shows what the frame law does in one look, at a size
where the wire is wider than its outline. Inside the project box the
spring is too small for that (`demos/tour/src/projectbox.rs:391`, a
few pixels wide at the section's camera). The project box then stops
carrying the spring's walls (its Pappus–Guldin volume, its lowest
corner on the boss top, the retired round-wire wall 1, and the
section passing over it), and those move to the new cell.
`demos/README.md:83` describes the cell and changes with it.

The second spring cannot be built until the frame question is
answered, so the cell lands with the answer, or lands first with the
twist-free spring alone.

Moved from `work/issues/` to `work/carverest/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

## A second case of the same need (2026-12-22, from PR 9154)

Ev, on two squares turned against each other: "something like 'always a
square cross section but rotating'" may want "a different tool". It does,
and it is this one. A square that stays the same square while it turns is
a sweep along a straight line whose section turns about the path, and its
corners run along helices. The rotation-minimizing frame turns about no
tangent, so no sweep writes it. A loft can't either: a loft states its two
ends, and its seams run straight between them, so halfway up a 45° turn
its square is 8% smaller (`cos 22.5°`).

So whatever answers this row should cover both: how a section turns as it
goes, as something the author states.

Raised from P2 to P1 on 2026-12-22, asked for in chat.

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.

## The design is settled (PR 10203, 2026-12-24)

Ev agreed that a sweep is one operation whose motion has several forms,
and that a helix is the first: an axis, a climb for each turn, how many
turns, and how the section stands to the axis. That form makes both this
spring and the square that turns as it goes along a straight line.
NEWVERBS builds it, so this row waits on its document and Python door.
What is left here after that is the spring comparison cell above.

## The screw is written (PR 10708)

A document and Python write both: the spring as `SweepMotion.screw` with
`ScrewStance.beside`, and the square that turns along a straight line
with `ScrewStance.across`. The spring comparison cell is left.

## Closed (2026-12-29)

The comparison cell is the tour's `springs` stop
(`demos/tour/src/springs.rs`): one square wire swept along a helix, where
it rolls 45.5° a turn against the axis, and swept along a screw, where it
keeps a face to the axis. The spring left `projectbox`, and its walls came
along: the volume against `A·L`, the lowest corner on the ground, no wall's
control net below it, and the retired round-wire wall. The section passing
over the spring was about the box, and went.

What is held of the new spring: its inner wall stands at one distance from
the axis from end to end, and its outer wall at another; its volume is the
section through the axis times the way the wire's middle goes round; its
ends are flat. The same reader finds no wall of the other spring at one
distance, and that spring's wire ends rolled by `2π·sin α` a turn.

Left elsewhere: a screw's walls mesh ten times as finely as the loft's
(`work/newverbs/a-helix-is-meshed-along-its-straight-flank.md`), and a
path that leaves its plane is in no document
(`work/pydoor/the-klein-loop-sweep-has-no-document-spelling.md`).

2027-01-02 (LATHE): the fitted sweep along the helix is gone, and that spring
is a loft through copies set along it. It rolls as before.
