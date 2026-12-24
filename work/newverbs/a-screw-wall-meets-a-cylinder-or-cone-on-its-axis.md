---
id: a-screw-wall-meets-a-cylinder-or-cone-on-its-axis
kind: unit
title: A thread meets a coaxial cylinder or cone, so a chamfered or countersunk mouth can be threaded
status: parked
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P1
cost: H
blocked_on: [a-screw-wall-cut-square-keeps-its-screw]
---

The prototype proves a coaxial cylinder clear and knows no crossing with one
or with a cone, so a chamfered hole and a countersink were never tried.
Where a screw meets either is a curve known in advance.

**A cylinder as wide as the thread is one of these, and the common one.**
Joining a bar on a thread's end works where the bar is wider than the crest
or thinner than the root. A shank of the crest's own radius, or of one
between, refuses (`PairRefusalSite::ScrewStand`): in the plane that the two
ends share, its rim runs along the crest's arc or crosses the section. So
does a blank of the crest's radius less a die. The operand gate reads the
stand of the bar's face to the wall (`geom_brep::screw_stand`), and a bar
that touches the wall only in that end plane is refused there with the rest.

**Review: dual, letter H.**
