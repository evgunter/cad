---
id: a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone
kind: issue
title: A plane horn at a vertex shared alone keeps its reach past the vertex where its line's far end rounds into the cell's reach, so a coplanar sector beside it is parted by no separator at Interval
status: open
opened: 2026-12-17
priority: P2
cost: E
---

Found by `embedcorner/sectors-at-a-vertex` (PR 9515), measuring its
body row
`rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`.

## What

PR 9515 cuts a plane line corner's reach at a vertex shared alone
(`injective.rs`, `present_plane_corner`). The cut needs three things:
- the corner's curve leaves the vertex forward along the line;
- no wall is beside;
- no far corner is in reach.

Then the horn is read as its quadrant at the vertex, and the wedges'
plane parts a coplanar sector beside it.

Take the union of the filleted block `[−1, 1] × [−1, 1.5]` (fillets of
radius 0.1) and the resting prism. The horn at the left joint is face
`11v5`; its line runs from `(−1, 1.4, 1)` to `(−1, 1.4707…, 1)`.

At `Interval`, as built and a hundred units out, the horn's affine
reach is `x = (−2.5e−14, 1.0000000000001075)`. That runs a rounding
past the line's far end `V′`, so `V′` is in reach and the line is read
from both ends. So the cut is not made. The horn stays
`Through(YLo, …)`, and the pair `9v3`/`11v5` refuses
`Uncertified { shared: Vertex(18v1), arm: Departure }`.

At `f64`, and at `Interval` in the other three poses, the cut is made
and the body is embedded.

## Where to look

The far corner's guard is the conservative half of the cut. Its edge
`O′` is decided only off the line, as rising in `y` within `R`. It is
not decided against the vertex's line `x = vx`.

A test that `O′` lies strictly past `x = vx` wherever it is in `R`
would make the cut sound with a far corner. Such a test is
`wall_past` on `Side::XLo` / `XHi` at `vx`, the test `walls_read` already
runs for the line.

Argued in PR 9515's thread: for a valid face, `O′` cannot reach
`x < vx` in `R` while `O` leaves forward. `O′` would roof `E` inside
`R`, and `O` could leave the roof only backward. So the test should
never refuse a valid face; it is a guard of form.

The same test over the walls beside would relax the walls guard too.

Pinned: the body row's `Interval` as-built and out cells.
