---
id: a-bend-and-a-taper-of-2e-4-half-angle-refuse-at-the-edge-pair-basin
kind: issue
title: A bent pipe that tapers by 0.1 mm over half a metre refuses at the at-rest census: two edges that meet at a very small angle do not settle
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the lane that made a taper into a bend re-import (branch
`importgate/tapered-bends`).

## What

A hand-written STEP file: a pipe of radius 250 mm bends 1 rad on a ring of
1 m and then runs straight for 500 mm while its radius goes to 250.1 mm.
Every edge builds on its closed form and the body refuses at the shared
at-rest gate, at ε 1e-9:

```
CensusUnsupported { subject: Entity(Edge(..)), cause: Meeting(MeetUnread(Unsettled(Meter { row: "geom_brep::EdgePairPose::Basin" }))) }
```

on two or more edges. With the radius going to 251 mm (half-angle 0.002) it
imports at ε 1e-9 and 1e-12 and refuses at 1e-6 with the same message, and
at 255 mm it imports at all three.

At each end of the joint a line of the cone's meets a circle arc of the
bend's at the taper's half-angle, 2e-4 rad here, so that is the pair to look
at first; which pair refuses was not traced. An arc and a line that leave a
shared vertex tangent, a plain pipe's, are read.

**A fillet's mitre at a nearly straight corner has it too** (2026-12-26, BAND).
Two top edges that turn by 0.3° or 0.1° between walls that lean unequally, both
filleted at 0.1, 0.03 or 0.01 at ε 1e-6 (`band_turn_overrun_fillet`'s needle).
The body passes `validate_geometric` and has the volume of a closed form, and
`validate_pseudomanifold` answers this on two edges. At 1e-9 and 0.01° it
reads them.

**A Boolean's body has it too** (2027-01-02, the cone-axis lane). A cone of
radius and height 1, cut by a plane tilted −1.2 rad that passes its apex at
0.1 mm, at ε 1e-6: every op in both orders builds and passes tier 3, and tier 3'
answers this on all six. At 1 mm it reads, and at ε 1e-9 it reads at 10 µm and
at 1 µm. Which pair refuses was not traced. Ranked P2 since: an import, a
fillet and a Boolean each reach it, and the last two hand out a body that no
reader can finish.

## Done when

The body passes the gate at ε 1e-9, or refuses naming the angle.
