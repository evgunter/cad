---
id: turned-rims-tangent-at-their-end-refuse-slowly-at-1e-12
kind: issue
title: Turned rims tangent to their wall at the end refuse at 1e-12 only after a minute or two
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by PR 10021's review, and measured again on PR 10186.

## What happens

The pose is `rim_rows`' `read(rim, lean, by)`: a quarter rim of radius
0.225 m on a partner, and a wall 0.3 m tall leaning off it by
`[0.06, 0.03, end]` metres. `end` is 0 (the rim is tangent to its wall at
its end) or puts the node 0.9 ε either way from there. Turn A is 0.7 rad
about `(1, 2, 3)`, turn Z 1.1 rad about `z`.

At ε 1e-12, seconds to answer:

| partner, turn, end | before PR 10021 | PR 10021 | PR 10186 with 9947 |
| --- | --- | --- | --- |
| cylinder A, tangent | 9.3 | 113 | 117, refuses |
| cylinder A, −0.9 ε | 9.3 | 71 | 57, refuses |
| cylinder A, +0.9 ε | 10 to 53 | about 70 | 60, refuses |
| cylinder Z, tangent | not measured | not measured | 109, refuses |
| torus A, tangent | 10.0 | 159 (127 on its landed head) | 73, refuses (†) |
| torus Z, tangent | 13.0 | 118 | 55, refuses (†) |
| sphere A, +0.9 ε | 10 to 53 | about 70 | 34, refuses |
| sphere Z, tangent | 10.1 | 58 | 0.3, certifies |
| sphere Z, −0.9 ε | 10.3 | 70 | 0.3, certifies |
| cone A, tangent | 9.9 | 132 | 8.5, refuses |
| cone Z, tangent | 10.0 | 136 | 6.7, refuses |
| cone A and Z, −0.9 ε | 10.7 and 9.8 | 71 and 65 | 6.3 and 3.8, refuse |

(†) The torus of the last column is not the review's, whose radii the
report does not give: it has a tube of 0.1 m, the rim 0.5 rad up its outer
side. Unturned, that one refuses in 21 s. The columns are from three boxes,
the last with three other poses beside it, so they are good to a factor of
about two.

PR 10186 reads a sphere on no axes of its own, and all but one of the
sphere's poses then certify. The cone's refusals are fast again. What is
left is the cylinder, the torus, and the sphere at +0.9 ε under turn A.

The refusals are typed: the tube's margin in band about zero, or a box's
boundary walk that resolves no count (the tangent cylinder).

## Not traced

Where the time goes. The cylinder and the torus have axes, so a reading at
a point against them goes through the stored frame's rounding, as the
sphere's did before PR 10186. Whether that is the cause here is a guess.

## Done when

These poses answer at 1e-12 in about the time the unturned ones take.
