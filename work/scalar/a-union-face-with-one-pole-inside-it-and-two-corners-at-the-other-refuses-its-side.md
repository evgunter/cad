---
id: a-union-face-with-one-pole-inside-it-and-two-corners-at-the-other-refuses-its-side
kind: issue
title: A ball's face with one pole inside it and two corners at the other refuses: check 6 cannot tell its side
status: open
opened: 2026-12-26
priority: P1
cost: M
---


## What a user meets

A ball of radius 1, one full revolve, with a round hole of radius 0.1 at height
0.1 on the revolve's seam, less a wedge of 30 degrees at azimuth 30 above height
0.6 (its edge on the axis), united with a wedge of 30 degrees at azimuth 150 over
heights 0.6 to 2. The union refuses:

> the Boolean's result is not a finished body, so no body is returned: which
> side of a curved face its boundary encloses cannot be read: its boundary
> passes both poles of its surface as often as each other, and is not shown to
> pass each of them just once

Before PR 11204 (at `3feec25154`) it built: volume 7.241288713, with
`validate_geometric` and `validate_pseudomanifold` clean. The ball drawn as one
arc, as two arcs or from the top down refuses alike.

## The cause

The ball's face passes the upper pole twice, at the notch and at the wedge. The
lower pole is reached only by what the hole leaves of the seam, which the face
has on both sides, so it is a point inside the face. `PolePasses`
(`crates/topo/src/spline_trim.rs`) tells a face's bit by the turns that its
boundary makes at the two poles: the other bit moves them by one turn for each
pass, and by two for a pole inside. Two and two are alike, so the turns agree
under both bits and nothing tells them apart. A face with two corners at each
pole refuses for the same reason; no user's body with one is known, since the
second notch at a pole refuses in the join.

The angles would tell: the face's corners at a pole add up to less than a full
turn under the right bit alone. That is a reading of an angle, with a lever and
a band, and not of integers.

## Done when

The union above builds, and is refused with the face's bit turned.
