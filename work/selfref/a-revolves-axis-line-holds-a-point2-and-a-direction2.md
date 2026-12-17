---
id: a-revolves-axis-line-holds-a-point2-and-a-direction2
kind: unit
title: A revolve's axis is one Axis2 read in its profile's coordinates, so it can turn about a piece of its own profile
status: parked
opened: 2026-11-02
priority: P1
cost: M
blocked_on: [a-profile-director-holds-one-direction2-and-reads-a-straight-pieces-heading]
parent: a-profile-cannot-refer-to-its-own-earlier-parts
---


U7 of `work/selfref/a-profile-cannot-refer-to-its-own-earlier-parts`. It
was added by the designers on the residue fork (Q11) and ruled on
`[ev]` PR 6346.

`[variables.poses]` says a revolve's axis is an `Axis2` in its
profile's coordinates. `Node::Revolve` still holds
`axis_through: [S; 2]` (two `Length`s) and `axis_heading` (an `Angle`)
(`crates/editor-core/src/node.rs`, the `Revolve` variant; it is read in
`eval/wire.rs` `axis_heading`).

The build replaces both with one read of an `Axis2`, a line of the
profile (PATHS-DESIGN §1b): the line along a straight piece
(`Along { piece }`, a read that follows the piece), or the profile's
x or y axis moved by two slides and a spin (with no moves, the axis
itself). The node becomes
`Revolve { profile, axis, angle }`. It holds no number for its axis
and no written point of its own (Ev's "no numbers fallback"), and no
sense: the angle is signed, and a negative angle turns the other way.
`axis_through`, `axis_heading`, `SlotId::Origin` and
`SlotId::AxisHeading` go; the 3-D `axis` output stays, as the lift
coaxial mates read. If old documents are migrated (optional: nothing is released, and
re-authoring the fixtures also works), an old document's three
numbers become a line of the profile, its x axis moved by those two
slides and that spin. The `Axis2` kind is built here, on U1 and U4's variable kinds; a
line moved by a spin also needs
`a-profile-point-has-no-2d-spin-move`. The GUI half (the drawn axis,
the pick, **Flip**) is `work/ux/the-revolve-axis-is-not-drawn.md`.
Cut by the VSEAM orchestrator.
