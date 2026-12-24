---
id: the-revolve-axis-is-not-drawn
kind: issue
title: a revolve's axis is only numbers in Properties - not drawn, not pickable, and not re-pointable at a datum once made
status: closed
opened: 2026-12-10
priority: P1
cost: H
branch: ux/axis-pick
refs: [a-profile-cannot-be-re-seated-on-a-datum]
closed: 2026-12-24
pr: 10292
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

**The axis is one read of a line of the profile.** The revolve reads
one `Axis2` (`[variables.kinds]`): a directed line in its profile's
plane, the same line wherever along it its point sits. It holds no
number for its axis. A line of the profile is one kind
(PATHS-DESIGN §1b):

- every profile has two lines without being asked, its x and y axes.
  For a profile drawn on a datum, these are that datum's axes;
- picking a straight piece gives the line along it, `Along { piece }`:
  through where the piece starts, along its ray, by the piece's
  minted step id. This is "revolve about this edge". It is a read of
  the piece, not a copy, so it follows the piece when the profile is
  edited;
- any other line is the x or y axis moved by a slide along x, a slide
  along y and a spin, each move its own row. This is the datum whose
  plane is always the profile's: it is written in the profile's
  coordinates, so it cannot leave the plane and nothing checks that it
  lies in it.

Stored, a line is one of two variants, the read of a piece or an axis
moved (the x or y axis itself is the second with no moves): two ways
to make one kind, and every reader of a line takes either.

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
numbers become a line of the profile, its x axis moved by those two
slides and that spin.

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
profile's lines: its straight pieces, its x and y axes and the lines
it already has. **New axis line** makes a line where the axis is (its
moves read off where it stands) and re-points to it. A line is drawn
in the sketch and listed in the profile's rows, with no graph box of
its own.

**A 3-D datum** reaches the axis through the frame the profile is
drawn on: draw the profile on datum D, and D's x and y axes are the
profile's own. Moving D then moves profile, axis and body together.
Clicking D in the axis pick seats nothing, says why (D is not in the
profile's coordinates), and offers a lead that opens the profile's
**Draw on…** re-pick with D seated, listing what moves: every reader
of the profile moves with it.

**Putting an existing profile on a datum** is that re-pick, and it is
part of this work: a profile made free or on a face, and revolved,
is re-seated on D afterwards, and its revolve, its axis and every
other reader move with it. The profile's frame is one `Frame` read,
`ProfileProgram::on: Option<DrawnOn>` (`crates/editor-core/src/program.rs:528`),
and editor-core already evaluates a profile drawn on a datum
(`frame_datum`, `crates/editor-core/src/eval/wire/pose.rs`). Two cases:

- **from a face to a datum** is viewer work only. The `Frame` slot
  is re-picked through the generic Re-pick tool, which writes the slot
  door's `SetParam` (`repick_write`, `crates/viewer/src/combine.rs:973`).
  Its seat (`FaceRole::DrawnOn`, `crates/viewer/src/combine.rs:1035`)
  takes faces only, so it learns to seat a datum (whose output is a
  `Frame`, the slot's kind), and the tool gets the **Draw on…** name
  and the list of what moves. A profile that traces faces of the old
  face's body keeps those reads; whether they still stand on the
  datum is the slot door's frame rules' call (`check_written_node`),
  and the list of what moves names them;
- **from free to a datum, or from a frame back to free**, needs an
  editor-core door. A free profile has no `Frame` slot to re-pick,
  `on` is written only when the profile is inserted (the draw-on-face
  action), and `SetProgram` cannot carry the plane by construction
  (DM6, its `compile_fail` doctest in `crates/editor-core/src/edit.rs`).
  The door writes `on` whole, through `check_written_node` as the slot
  door does.

**No default axis.** With a profile selected, **Revolve** opens the
axis pick with the candidates drawn, and the click inserts the revolve
with a full turn, as one undo step. The axis is an operand, seated by
pick like a subtract's tool, and the pick that creates is the pick
that re-points. This settles the revolve line of
`creation-defaults-the-author-would-not-keep`.

## Order

Drawing the axis needs none of this: it reads today's `axis` output
and lands now. Picking and re-pointing wait on SELFREF U1, U3 and U4
and on U7 (`work/selfref/a-revolves-axis-line-holds-a-point2-and-a-direction2.md`),
and lines moved by a spin on
`work/selfref/a-profile-point-has-no-2d-spin-move.md`. Re-seating a
profile from a face to a datum waits on nothing; from free, on the
editor-core door above. A path sweep's
`heading`, a bare `Angle` in the profile's plane, is the same class
and wants a `Direction2` read; it needs its own row.

## State (2026-12-13)

The axis is drawn by PR 8981 (`ux/viewport`). The re-seat on a datum,
which waits on nothing, is its own row,
`a-profile-cannot-be-re-seated-on-a-datum`. What is left here (the
axis as a line of the profile, its pick, re-pointing, no default axis)
waits on SELFREF's
`work/selfref/a-revolves-axis-line-holds-a-point2-and-a-direction2.md`,
so the row is parked on it.

## Landed: the display half, on today's stored axis (PR 8981)

While a revolve, or a profile a revolve reads, is the selection, its
axis is drawn in the construction lane (`sketch::revolve_axes`). It is
read from the node's axis-kind output in the profile's space, so on a
profile drawn on a face it stands on that face. It spans the profile's
extent along the axis with a margin, as a dash-dot line with an
arrowhead at its head and a three-quarter arc about the head arrowed
the way the revolve's evaluated angle turns (right-handed for a
positive angle, as the kernel turns it). It is sized on screen, not
picked, and hidden with the profile's outline.

Still open: the axis as a line of the profile (the design above), the
kernel half, and the pick.

## Asked for again (2026-12-23)

A person making a sphere from a half disc: "you can't (as far as i can
tell) select the axis to rotate around by just clicking the straight
part of the semicircle, and instead have to figure out where it is".
That click is this row's `Along { piece }`.

The kernel half no longer waits for the whole SELFREF chain: U7 is
worked first (its row says why). The viewer's pick follows it.

## Closed (2026-12-24)

PR 10323 (the document) and PR 10292 (the window). A revolve turns about a line of its profile, which it follows. Revolve asks for the line: a click on a straight side or on the x or y axis of the profile makes it, and a line that will not do says why on its hover. A revolve that is there has its axis as a row, with Re-pick… and Flip. A datum is taken by seating the profile on it, whose axes are then the datum's.
