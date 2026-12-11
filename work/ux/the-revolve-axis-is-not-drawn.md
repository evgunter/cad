---
id: the-revolve-axis-is-not-drawn
kind: issue
title: a revolve's axis is only numbers in Properties - not drawn, not pickable, and not re-pointable at a datum once made
status: open
opened: 2026-12-10
priority: P1
cost: H
design: true
---

## Finding

`Revolve` on a profile writes `origin x`, `origin y`, `axis heading`
and `revolve angle` rows; the viewport draws the resulting solid and
no axis, and there is no gesture for choosing the axis (an edge of the
profile, a datum axis, a straight edge of a body). To revolve about a
profile edge the author works out its coordinates and heading in
`pi rad` by hand.

Ev (in chat, 2026-12-10) made a revolve and found no way to switch
its axis to a datum afterwards: the node stores `axis_through: [x, y]`
and `AxisHeading` as numbers in the profile's 2-D coordinates
(`crates/editor-core/src/node.rs:1643`), so there is nothing to
re-point. Ev's direction: the axis is a **reference**, not numbers,
with no numbers fallback, and a datum standing for it has the
profile's plane as its own.

## Design

**The axis is one read of a line in the profile's own coordinates.**
The revolve reads one `Axis2` (`[variables.kinds]`): a directed line
in its profile's plane, the same line wherever along it its point
sits. It holds no number for its axis. The read is one of
(PATHS-DESIGN §1b):

1. a straight piece of the profile, `Along { piece }`: through where
   the piece starts, along its ray, by the piece's minted step id.
   This is "revolve about this edge", and it follows the edge when
   the profile changes;
2. the profile's own x or y axis. For a profile drawn on a datum,
   this is that datum's axis;
3. a named axis line the profile owns: a line through a `Point2`
   along a `Direction2`, each read off a piece, or moved from 1 or 2
   by a slide or a spin. Its numbers, if it has any, are its own rows.
   It is the datum whose plane is always the profile's: it is written
   in the profile's coordinates, so it cannot leave the plane and
   nothing checks that it lies in it.

No 3-D pose is read by the axis slot. A datum's axis or a body's edge
is an `Axis`, not an `Axis2`: a kind mismatch at the door, never an
in-plane check (`[variables.poses]`: an incidence is a construction,
never a check between two; the check the revolve once made is F15 in
`docs/predicate-dimension-audit.md`). A free profile lifts nowhere, so
a profile exposes no plane as a role.

**Stored.** `Revolve { profile, axis, angle }`. There is no sense
field: the angle is signed (a negative angle turns the other way,
`partial_angle_reverses` in `crates/sweep/src/revolve/mod.rs`), so the
way the revolve turns is stored once. `axis_through`, `axis_heading`
and their slot ids go. The node's 3-D `axis` output stays: it is the
lift that coaxial mates and the coincidence door read. If old
documents are migrated (optional: nothing is released, and
re-authoring the fixtures also works), an old document's three
numbers become a named axis line, the profile's x axis moved by
those two slides and that spin.

**Refusals**, all typed: at the edit door and at load, a 3-D pose (a
kind mismatch), a line from other coordinates (§1b's refusal), and an
arc piece (a role the verb does not draw); a piece the program later
drops leaves the read unresolved, never re-pointed; at evaluation,
only the revolve's existing refusal of a profile that crosses its
axis.

**Gestures.** While the revolve or its profile is selected, the
viewport draws the axis on the profile's plane as a dash-dot line,
with an arrow for the way it turns. The Properties row reads
`axis: along piece 4 of "Profile 1"` with the **Re-pick tool…**
button and **Flip**, which negates the angle. Re-pick highlights the
profile's straight pieces, its x and y axes and its named axis lines.
**New axis line** makes a named line where the axis is and re-points
to it. A named line is drawn in the sketch and listed in the
profile's rows, with no graph box of its own.

**A 3-D datum** reaches the axis through the frame the profile is
drawn on: draw the profile on datum D, and D's x and y axes are the
profile's own (item 2). Moving D then moves profile, axis and body
together. Clicking D in the axis pick seats nothing, says why (D is
not in the profile's coordinates), and offers a lead that opens the
profile's **Draw on…** re-pick with D seated, listing what moves:
every reader of the profile moves with it. That re-pick does not
exist yet: the `Frame` slot goes through the generic Re-pick tool,
whose seat (`FaceRole::DrawnOn`, `crates/viewer/src/combine.rs:1035`)
takes faces only, so it has to learn to seat a datum.

**The default axis is Ev's ruling.** Either:

- **none**: with a profile selected, **Revolve** opens the axis pick
  with the candidates drawn, and the click inserts the revolve with a
  full turn, as one undo step. The axis is an operand, seated by pick
  like a subtract's tool; the pick that creates is the pick that
  re-points; or
- **the left-most straight piece with the whole profile to one
  side**: the revolve inserts at once. A rectangle has four such
  pieces and a circle none, so a profile with no straight piece needs
  a second rule that writes a number.

That ruling settles the revolve line of
`creation-defaults-the-author-would-not-keep`.

## Order

Drawing the axis needs none of this: it reads today's `axis` output
and lands now. Picking and re-pointing wait on SELFREF U1, U3 and U4
and on U7 (`work/selfref/a-revolves-axis-line-holds-a-point2-and-a-direction2.md`),
and named lines moved by a spin on
`work/selfref/a-profile-point-has-no-2d-spin-move.md`. A path sweep's
`heading`, a bare `Angle` in the profile's plane, is the same class
and wants a `Direction2` read; it needs its own row.
