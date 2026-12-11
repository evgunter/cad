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
(`crates/editor-core/src/node.rs:1636`), so there is nothing to
re-point.

## Direction (Ev, in chat, 2026-12-10)

The revolve's axis is a **reference**, not numbers, and Ev does not
want a numbers fallback. Ev's suggestion: it points at a datum, and
the datum's plane is always taken to be the profile's plane.

How that sits on `[placement.datums]` (`docs/DESIGN.md:2030`): a datum
is a bare frame placed by mates, and an axis is read off it through a
role. "Its plane is the profile's plane" is a datum whose xy plane is
mated to the profile's plane. What that mate leaves free is two
in-plane slides and a spin, exactly today's `x`, `y` and heading. So:

- `Revolve` on a profile inserts a datum placed on the profile's plane
  and a revolve reading that datum's x axis. The three numbers become
  the datum's placement values, edited in its rows like any datum's,
  and the axis is a drawn, pickable recipe object.
- The axis can be re-pointed at any axis role that lies in the
  profile's plane: another datum's, a straight segment of the profile,
  a straight edge of a body. A datum on the profile's plane cannot
  leave it; any other target is checked, and one that leaves the plane
  refuses with a typed reason (no silent projection).
- The default placement is on the profile's left-most straight
  segment, which also settles the default in
  `creation-defaults-the-author-would-not-keep`.

Open for the design pass:

1. Whether a profile exposes its plane as a role a mate can read. A
   profile on a face reads the face's chart; a free profile's plane is
   its frame's xy. If not, that door comes first.
2. How the stored revolve changes: the axis slots are replaced by a
   read. That is a persist format change with a migration for
   documents holding the old slots (move the old numbers onto a minted
   datum).
3. Whether the auto-made datum is drawn in the graph as its own box or
   folded under the revolve.

## Fix (display, whatever the stored shape)

Draw the axis while the revolve is selected, and offer the profile's
straight segments, datum axes and the world axes as picks for it.

## Landed: the display half, on today's stored axis (`ux/viewport`)

While a revolve, or a profile a revolve reads, is the selection, its
axis is drawn in the construction lane (`sketch::revolve_axes`): read
from the node's `axis` output, on the profile's plane wherever the
profile is drawn, spanning the profile's extent along it with a margin,
as a dash-dot line with an arrowhead at its head and a three-quarter
circle about its head arrowed the way the revolve turns (the angle's
sign, right-handed about the heading). Sized on screen.

Still open: the axis as a reference (PR 8952) and the picks it offers
(profile segments, datum axes, the world axes).
