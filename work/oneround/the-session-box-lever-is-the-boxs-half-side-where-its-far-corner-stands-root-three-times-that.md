---
id: the-session-box-lever-is-the-boxs-half-side-where-its-far-corner-stands-root-three-times-that
kind: issue
title: Lever::session_box() is the box's half-side E where the box's far corner stands √3·E from its centre, so the universal arm is shorter than the region it governs
status: open
opened: 2026-12-01
priority: P2
cost: M
---


## The finding

Raised by `oneround/sizes-from-geometry` (PR 7628) as its Z8(c), from its delta
read's note that the tree has two session-box doors differing by √3.

`geom_core::Lever::session_box()` (`predicate.rs`) is `SESSION_BOX_EXTENT`, E =
1e3 m: "the conservative universal arm where no geometry is in hand". The box is
the cube of half-side E about the origin, so its far corner stands √3·E from the
centre, and from a point `d` out it stands `√3·E + d`
(`geom_core::tolerance::session_box_reach_from`, which PR 7628 added and rounds
outward). `crates/geom-core/README.md`, "Float rounding": "A lever is never
shorter than the region its verdict governs". A Zero levered at E over the whole
box is read at an arm shorter than the box by √3.

## Where it is read

21 uses in 9 files on main at `3d9e7decae` (`git grep 'Lever::session_box'`):
editor-core's `mate/value.rs` (5; among them the gesture read-back, which has
its own row on ONEHOME) and `mate/turn.rs` (2), geom-core's
`linalg/rigid_motion.rs` (4), topo's `session_box.rs`, sweep's `skin.rs`, and
tests and an example.

## The fix, and what it moves

The arm of "the whole box, no geometry in hand" is the box's far distance from
the site the datum is read at: √3·E at the centre, `session_box_reach_from(d)`
from a point. One door, read from above. A longer lever makes a Zero harder to
read, so a unit that converts the 21 uses counts every outcome that moves at
three ε, and a class of valid bodies that newly refuses goes to Ev before it
lands (PR 7140).

With PR 7948's text (a tilt times a lever alone proves no definite sign) a
reader that takes a definite sign at this arm is a second question for the same
unit: list which of the 21 do.
