---
id: a-revolves-axis-line-holds-a-point2-and-a-direction2
kind: unit
title: A revolve's axis is one Axis2 read in its profile's coordinates, so it can turn about a piece of its own profile
status: closed
opened: 2026-11-02
priority: P1
cost: M
parent: a-profile-cannot-refer-to-its-own-earlier-parts
closed: 2026-12-24
pr: 10323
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

## 2026-12-23: worked before U1, U3 and U4 (UX orchestrator, cross-program sitting)

The order was U1 → U3 → U4 → U7. U7 does not need the three before it:

- A revolve reads its profile from outside. It needs no step-order rule
  inside one program, which is what U3 adds.
- `Along { piece }` reads the straight piece's start and ray. U2's
  record (`profile::prefix_emission`) already answers both.
- The other form, the profile's x or y axis moved by two slides and a
  spin, holds two `Length`s and an `Angle`, which exist. It reads no
  `Point2` and no `Direction2`, so it does not wait for
  `a-profile-point-has-no-2d-spin-move` either.

So the `Axis2` kind is built here on its own, in the shape that U1's
`Pose2Def` can later sit beside. A person asked for it
(`work/ux/the-revolve-axis-is-not-drawn.md`), and nobody was on the
chain. If the build shows a dependency that this misses, the lane stops
and says so.

**Old files (2026-12-23).** Nothing is migrated at load: before release
the format has no migration (DESIGN, Band 4), and a file with the old
revolve refuses. People do have such files now, so a script outside the
product rewrites one.

## Closed (2026-12-24)

PR 10323. The node is `Revolve { profile, axis, angle }`, and its axis is one line of the profile: along a straight piece, which it follows, or the x or y axis moved by two slides and a spin. The kind stands on its own (`Pose2Def`), since it needed none of U1, U3 and U4. The pick is `work/ux/the-revolve-axis-is-not-drawn.md`.
